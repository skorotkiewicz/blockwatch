// blockwatch.rs - an eternalist coordinate clock. std only, no deps.
// build: rustc -O blockwatch.rs
// run:   ./blockwatch --event 1798761600:"new year 2027"
// keys:  arrows or h/l pan · +/- zoom · space = here · q quit

use std::io::{Read, Write};
use std::os::raw::{c_int, c_ulong};
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, thread};

const NS: i128 = 1_000_000_000;
// cosmic chart: FLRW comoving time, origin at the hot big bang.
// 13.787 Gyr (Planck 2018) in Julian years. uncertainty ±0.020 Gyr,
// so only the first two digits are physical; the rest is gauge.
const AGE_S: i128 = 435_084_631_200_000_000;
const SOL: i128 = 86_400 * NS; // earth spin period: an oscillator, not a unit

const B: &str = "\x1b[1;92m"; // bright green: here
const G: &str = "\x1b[32m";   // green: the block
const E: &str = "\x1b[92m";   // light green: events
const D: &str = "\x1b[2;32m"; // dim green: gauge and chrome
const R: &str = "\x1b[0m";

struct Ev { t: i128, label: String }

fn now_ns() -> i128 {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    d.as_secs() as i128 * NS + d.subsec_nanos() as i128
}

#[cfg(target_os = "linux")]
const TIOCGWINSZ: c_ulong = 0x5413;
#[cfg(target_os = "macos")]
const TIOCGWINSZ: c_ulong = 0x40087468;
const TCSANOW: c_int = 0;

#[repr(C)]
struct Winsize {
    row: u16,
    col: u16,
    x: u16,
    y: u16,
}

extern "C" {
    fn tcgetattr(fd: c_int, termios: *mut u8) -> c_int;
    fn tcsetattr(fd: c_int, action: c_int, termios: *const u8) -> c_int;
    fn cfmakeraw(termios: *mut u8);
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
}

// Oversized, correctly aligned storage for the platform's termios structure.
struct Raw([u64; 32]);

impl Raw {
    fn enter() -> Option<Self> {
        let mut saved = [0_u64; 32];

        // SAFETY: this buffer is aligned and larger than termios on Linux/macOS.
        unsafe {
            if tcgetattr(0, saved.as_mut_ptr() as *mut u8) != 0 {
                return None;
            }

            let mut raw = saved;
            cfmakeraw(raw.as_mut_ptr() as *mut u8);

            if tcsetattr(0, TCSANOW, raw.as_ptr() as *const u8) != 0 {
                return None;
            }
        }

        Some(Self(saved))
    }
}

impl Drop for Raw {
    fn drop(&mut self) {
        // SAFETY: this is the saved termios buffer captured in enter().
        unsafe {
            let _ = tcsetattr(0, TCSANOW, self.0.as_ptr() as *const u8);
        }
    }
}

struct Screen;

impl Screen {
    fn enter() -> Self {
        print!("\x1b[?1049h\x1b[?25l");
        let _ = std::io::stdout().flush();
        Self
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        print!("\x1b[?25h\x1b[?1049l");
        let _ = std::io::stdout().flush();
    }
}

fn term_cols() -> usize {
    let mut ws = Winsize { row: 0, col: 0, x: 0, y: 0 };

    // SAFETY: ioctl writes one Winsize structure to this valid pointer.
    let result = unsafe { ioctl(1, TIOCGWINSZ, &mut ws) };

    if result == 0 && ws.col > 0 {
        ws.col as usize
    } else {
        80
    }
}

fn group(digits: &str) -> String {
    let n = digits.len();
    let mut s = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (n - i) % 3 == 0 { s.push(' '); }
        s.push(c);
    }
    s
}

fn parts(ns: i128) -> (String, String) {
    let a = ns.unsigned_abs();
    let g = group(&(a / NS as u128).to_string());
    let f = format!("{:09}", a % NS as u128)[..3].to_owned();
    (if ns < 0 { format!("-{g}") } else { g }, f)
}

fn cosmic_line(view: i128) -> String {
    let c = AGE_S * NS + view;
    let (g, f) = parts(c);
    let mut idx = g.len();
    let mut nd = 0;
    for (i, ch) in g.char_indices() {
        if ch.is_ascii_digit() {
            nd += 1;
            if nd == 3 { idx = i; break; }
        }
    }
    let note = if c < 0 { " · before block boundary: chart extrapolation" }
               else { " · dim digits: epoch gauge ±0.6 Ps" };
    format!("{B}{}{R}{D}{}.{} s{}{R}", &g[..idx], &g[idx..], f, note)
}

fn mag(ns: i128, sign: bool) -> String {
    let s = ns as f64 / 1e9;
    let a = s.abs();
    let (v, u) = if a < 1e3 { (s, "s") } else if a < 1e6 { (s / 1e3, "ks") }
                 else if a < 1e9 { (s / 1e6, "Ms") } else { (s / 1e9, "Gs") };
    if sign { format!("{v:+.2} {u}") } else { format!("{v:.2} {u}") }
}

fn marks(view: i128, span: i128) -> Vec<Ev> {
    let (lo, hi) = (view - span, view + span);
    let span_s = span / NS;
    let (u, kind) = if span_s <= 100_000 { (43_200 * NS, 0) }
                    else if span_s <= 100_000_000 { (1_000_000 * NS, 1) }
                    else { (1_000_000_000 * NS, 2) };
    let mut v = Vec::new();
    for k in lo.div_euclid(u)..=hi.div_euclid(u) {
        let label = match kind {
            0 => if k.rem_euclid(2) == 0 { "φ⊕ 0.0 · sol zero".into() }
                 else { "φ⊕ 0.5 · sol half".into() },
            1 => format!("{k} Ms · chart mark"),
            _ => format!("{k} Gs · chart mark"),
        };
        v.push(Ev { t: k * u, label });
    }
    v
}

fn strip(evs: &[Ev], now: i128, view: i128, span: i128, w: usize) -> String {
    let (lo, hi) = (view - span, view + span);
    let mut line = vec!['─'; w];
    line[0] = '├'; line[w - 1] = '┤';
    let col = |t: i128| -> isize {
        (((t - lo) as f64 / (hi - lo) as f64) * (w - 1) as f64).round() as isize
    };
    for e in evs {
        let c = col(e.t);
        if c >= 0 && c < w as isize { line[c as usize] = '┼'; }
    }
    let cn = col(now);
    if cn >= 0 && cn < w as isize { line[cn as usize] = '◆'; }
    else if now < lo { line[0] = '‹'; } else { line[w - 1] = '›'; }
    let mut s = String::new();
    for ch in line {
        let c = match ch { '◆' | '‹' | '›' => B, '┼' => E, _ => G };
        s.push_str(c); s.push(ch); s.push_str(R);
    }
    s
}

fn scale(span: i128, locked: bool, w: usize) -> String {
    let l = format!("-{}", mag(span, false));
    let r = format!("+{}", mag(span, false));
    let m = if locked { "you-are-here".to_string() }
            else { "view detached · space = here".to_string() };
    let mut v = vec![' '; w];
    let mut stamp = |pos: usize, s: &str| {
        for (i, ch) in s.chars().enumerate() {
            if pos + i < w { v[pos + i] = ch; }
        }
    };
    stamp(0, &l);
    stamp(w - r.chars().count(), &r);
    if m.chars().count() + 4 < w { stamp((w - m.chars().count()) / 2, &m); }
    format!("{D}{}{R}", v.into_iter().collect::<String>())
}

fn main() {
    let mut user: Vec<Ev> = Vec::new();
    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--event" && i + 1 < args.len() {
            if let Some((t, label)) = args[i + 1].split_once(':') {
                if let Ok(s) = t.parse::<f64>() {
                    user.push(Ev { t: (s * 1e9) as i128, label: label.into() });
                }
            }
            i += 2;
        } else {
            eprintln!("usage: blockwatch [--event <unix_seconds>:<label>]...");
            std::process::exit(1);
        }
    }

    let Some(_raw) = Raw::enter() else {
        eprintln!("blockwatch needs a tty");
        std::process::exit(1);
    };
    let _screen = Screen::enter();
    let mut out = std::io::stdout();

    let (tx, rx) = mpsc::channel::<u8>();
    thread::spawn(move || {
        let mut inn = std::io::stdin().lock();
        let mut b = [0u8; 1];
        while let Ok(1) = inn.read(&mut b) {
            if tx.send(b[0]).is_err() { break; }
        }
    });

    let ignition = now_ns();
    let (mut view, mut span, mut locked) = (ignition, 50_000 * NS, true);
    let mut seq: Vec<u8> = Vec::new();
    let mut cols = term_cols();
    let mut frame = 0u32;

    'run: loop {
        while let Ok(b) = rx.try_recv() {
            if seq.as_slice() == [27] && b == b'[' { seq.push(b); continue; }
            if seq.as_slice() == [27, b'['] {
                match b {
                    b'C' | b'A' => { locked = false; view += span / 4; }
                    b'D' | b'B' => { locked = false; view -= span / 4; }
                    _ => {}
                }
                seq.clear();
                continue;
            }
            seq.clear();
            match b {
                b'q' | 3 => break 'run,
                b' ' => locked = true,
                b'l' => { locked = false; view += span / 4; }
                b'h' => { locked = false; view -= span / 4; }
                b'+' | b'=' => span = (span / 2).max(NS),
                b'-' | b'_' => span = (span * 2).min(1_000_000_000 * NS),
                27 => seq.push(27),
                _ => {}
            }
        }

        let now = now_ns();
        if locked { view = now; }
        if frame % 40 == 0 { cols = term_cols(); }
        frame += 1;

        let w = cols.saturating_sub(4).max(24);
        let mut evs = marks(view, span);
        evs.push(Ev { t: ignition, label: "ignition · worldline bookmark".into() });
        evs.extend(user.iter().map(|e| Ev { t: e.t, label: e.label.clone() }));
        evs.sort_by_key(|e| (e.t - view).unsigned_abs());
        evs.truncate(7);
        evs.sort_by_key(|e| e.t);

        let (ug, uf) = parts(view);
        let phase = view.rem_euclid(SOL) as f64 / SOL as f64;
        let next0 = (SOL - now.rem_euclid(SOL)) as f64 / 1e12;
        let tau = (now - ignition) as f64 / 1e9;

        let mut f = String::new();
        let mut row = 1;
        let mut line = |s: String| {
            f.push_str(&format!("\x1b[{row};1H\x1b[2K"));
            f.push_str(&s);
            row += 1;
        };
        line(format!("{B}BLOCKWATCH{R}{D} · eternalist coordinate clock · a map, not a counter{R}"));
        line(format!("{D}all moments equally real · seconds only, decimal prefixes · no base 60{R}"));
        line(String::new());
        line(format!("t cosmic    {}", cosmic_line(view)));
        line(format!("t unix      {G}{ug}.{uf} s{R}"));
        line(format!("τ worldline {G}+{tau:.3} s{R}{D} since ignition · odometer, not countdown{R}"));
        line(format!("φ⊕ spin     {G}{phase:.5} rev{R}{D} · next sol zero in {next0:.2} ks{R}"));
        line(String::new());
        line(format!("{D}block window ±{} around {}{R}",
            mag(span, false), if locked { "here" } else { "view" }));
        line(strip(&evs, now, view, span, w));
        line(scale(span, locked, w));
        line(format!("{D}earlier and later in the same ink · Δ from here{R}"));
        for e in &evs {
            line(format!("{D}{:>12}{R}  {E}{}{R}", mag(e.t - now, true), e.label));
        }
        line(String::new());
        line(format!("{D}arrows pan · +/- zoom · space = here · q quit{R}"));
        let _ = out.write_all(f.as_bytes());
        let _ = out.flush();
        thread::sleep(Duration::from_millis(50));
    }

    drop(_screen);
    drop(_raw);
    let _ = out.flush();
    println!("the block remains.");
}
