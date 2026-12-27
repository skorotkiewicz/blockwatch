(() => {
  "use strict";

  // Operational definition: one day = 86,400 SI seconds; 10,000 C per day.
  // JavaScript time follows Unix time and does not represent leap seconds.
  const CHRONONS_PER_DAY = 10_000;
  const SECONDS_PER_DAY = 86_400;
  const RANGE_SECONDS = 43_200;
  const $ = (id) => document.getElementById(id);
  const slider = $("time-slider");
  let offsetSeconds = 0;

  const pad = (n, width = 2) => String(n).padStart(width, "0");
  const formatOffset = (seconds) => {
    if (seconds === 0) return "0 seconds from now";
    const abs = Math.abs(seconds);
    const sign = seconds < 0 ? "−" : "+";
    if (abs >= 3600 && abs % 3600 === 0) return `${sign}${abs / 3600} hour${abs === 3600 ? "" : "s"} from now`;
    if (abs >= 60 && abs % 60 === 0) return `${sign}${abs / 60} minutes from now`;
    return `${sign}${abs} seconds from now`;
  };
  const ordinal = (n) => {
    const s = ["th", "st", "nd", "rd"], v = n % 100;
    return n + (s[(v - 20) % 10] || s[v] || s[0]);
  };
  const buildGrid = () => {
    const g = $("grid-lines");
    const ns = "http://www.w3.org/2000/svg";
    const add = (x1,y1,x2,y2,strong=false) => {
      const l = document.createElementNS(ns,"line");
      Object.entries({x1,y1,x2,y2}).forEach(([k,v])=>l.setAttribute(k,v));
      if(strong) l.setAttribute("class","strong");
      g.appendChild(l);
    };
    // Perspective box: front and rear faces, then connecting depth lines.
    const A=[150,90],B=[570,90],C=[680,355],D=[260,355];
    const E=[75,175],F=[495,175],G=[605,440],H=[185,440];
    [[A,B],[B,C],[C,D],[D,A],[E,F],[F,G],[G,H],[H,E],[A,E],[B,F],[C,G],[D,H]].forEach((p,i)=>add(...p[0],...p[1],i%3===0));
    for(let i=1;i<6;i++){
      const t=i/6;
      const lerp=(a,b)=>a+(b-a)*t;
      add(lerp(A[0],D[0],t),lerp(A[1],D[1],t),lerp(B[0],C[0],t),lerp(B[1],C[1],t));
      add(lerp(A[0],E[0],t),lerp(A[1],E[1],t),lerp(B[0],F[0],t),lerp(B[1],F[1],t));
      add(lerp(D[0],H[0],t),lerp(D[1],H[1],t),lerp(C[0],G[0],t),lerp(C[1],G[1],t));
    }
  };
  const updateWorldline = (fraction) => {
    const ns = "http://www.w3.org/2000/svg";
    const path = $("worldline");
    const points = $("world-points");
    points.replaceChildren();
    const x0=130, x1=635, y0=365, y1=160;
    const coords=[];
    for(let i=0;i<=8;i++){
      const t=i/8;
      const x=x0+(x1-x0)*t;
      const y=y0-(y0-y1)*t + Math.sin(t*Math.PI*2)*22;
      coords.push([x,y]);
      if(i!==0 && i!==8){
        const c=document.createElementNS(ns,"circle");
        c.setAttribute("cx",x);c.setAttribute("cy",y);c.setAttribute("r","3.5");
        c.setAttribute("fill",i<4?"#68dfff":i>4?"#ffc58c":"#b29cff");
        points.appendChild(c);
      }
    }
    path.setAttribute("d",coords.map((p,i)=>(i?"L":"M")+p[0]+" "+p[1]).join(" "));
    // Place the observer marker along the schematic line. Clamp to the displayed segment.
    const t=Math.max(0,Math.min(1,fraction));
    const scaled=t*8, idx=Math.min(7,Math.floor(scaled)), local=scaled-idx;
    const p=coords[idx],q=coords[idx+1],x=p[0]+(q[0]-p[0])*local,y=p[1]+(q[1]-p[1])*local;
    ["you-point","you-halo"].forEach(id=>{ $(id).setAttribute("cx",x);$(id).setAttribute("cy",y); });
    $("you-stem").setAttribute("d",`M${x} ${y} V${Math.max(38,y-92)}`);
    $("you-label-bg").setAttribute("x",x-60);$("you-label-bg").setAttribute("y",Math.max(8,y-124));
    $("you-label").setAttribute("x",x);$("you-label").setAttribute("y",Math.max(27,y-105));
  };

  function render() {
    const now = new Date();
    const selected = new Date(now.getTime() + offsetSeconds * 1000);
    const start = Date.UTC(selected.getUTCFullYear(),selected.getUTCMonth(),selected.getUTCDate());
    const daySeconds = (selected.getTime()-start)/1000;
    const chronons = daySeconds / SECONDS_PER_DAY * CHRONONS_PER_DAY;
    const dayFraction = daySeconds / SECONDS_PER_DAY;
    const yearStart = Date.UTC(selected.getUTCFullYear(),0,1);
    const nextYear = Date.UTC(selected.getUTCFullYear()+1,0,1);
    const yearFraction = (selected.getTime()-yearStart)/(nextYear-yearStart);
    const dayOfYear = Math.floor((start-yearStart)/86400000)+1;
    const isNow = offsetSeconds === 0;

    $("date-line").textContent = selected.toLocaleDateString("en-GB",{timeZone:"UTC",weekday:"long",day:"2-digit",month:"long",year:"numeric"}) + " · UTC";
    $("chronon-value").textContent = chronons.toFixed(2).padStart(7,"0");
    $("day-progress").style.width = `${dayFraction*100}%`;
    $("progress-marker").style.left = `${dayFraction*100}%`;
    $("day-percent").textContent = `${(dayFraction*100).toFixed(4)}%`;
    $("iso-value").textContent = selected.toISOString().replace("T"," ").replace("Z","Z");
    $("day-index").textContent = `${ordinal(dayOfYear)} / ${Math.round((nextYear-yearStart)/86400000)}`;
    $("year-position").textContent = `${(yearFraction*100).toFixed(4)}%`;
    $("year-number").textContent = selected.getUTCFullYear();
    $("year-fill").style.width = `${yearFraction*100}%`;
    $("year-pin").style.left = `${yearFraction*100}%`;
    $("year-percent").textContent = `${(yearFraction*100).toFixed(4)}%`;
    $("year-day").textContent = `DAY ${dayOfYear} OF ${Math.round((nextYear-yearStart)/86400000)}`;
    $("offset-value").textContent = formatOffset(offsetSeconds);
    $("state-pill").textContent = isNow ? "NOW" : offsetSeconds < 0 ? "PAST COORDINATE" : "FUTURE COORDINATE";
    $("state-pill").classList.toggle("explore",!isNow);
    $("position-heading").textContent = isNow ? "Your position" : "Selected position";
    updateWorldline((offsetSeconds+RANGE_SECONDS)/(2*RANGE_SECONDS));
    $("sync-status").textContent = isNow ? "SYNCHRONIZED TO UTC" : "UTC REFERENCE · EXPLORING";
  }

  slider.addEventListener("input",()=>{offsetSeconds=Number(slider.value);render();});
  $("reset-now").addEventListener("click",()=>{offsetSeconds=0;slider.value="0";render();});
  document.querySelectorAll("[data-offset]").forEach(button=>button.addEventListener("click",()=>{
    offsetSeconds=Number(button.dataset.offset);slider.value=String(offsetSeconds);render();
  }));
  buildGrid();
  render();
  setInterval(()=>{if(offsetSeconds===0)render();},100);
})();