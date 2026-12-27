# ETERN — Eternal Clock

A local, dependency-free clock experiment inspired by eternalism and the block-universe interpretation of spacetime.

## Run

From this directory:

```sh
./run.sh
```

Then open <http://localhost:8000>.

You can also open `index.html` directly, but a local server is recommended.

## The time system

ETERN uses a decimal coordinate within each UTC day:

- 1 operational day = 86,400 SI seconds
- 1 day = 10,000 Chronons (C)
- 1 C = 8.64 seconds
- 1 hour = 416.666… C
- 1 minute = 6.944… C
- 1 second = 0.1157407… C

The display calculates the Chronon coordinate from the selected instant's fraction of its UTC day. It does not use base 60 to express the time coordinate.

## Important scientific distinction

Eternalism is a philosophical position about the ontology of past, present, and future. It does not imply that time is literally a spatial axis that an observer can freely navigate, nor does it define a universal present. In relativity, simultaneity depends on the observer's reference frame.

The spacetime diagram in this prototype is illustrative. Its worldline is not measured physical motion. The “future” slider shows hypothetical coordinates relative to the current instant; it does not reveal or predict future events.

This prototype uses JavaScript's Unix-time model. JavaScript dates do not represent leap seconds, so a UTC day is operationally treated as 86,400 seconds.

## Files

- `index.html` — structure and SVG visualization
- `style.css` — responsive visual design
- `app.js` — clock calculations and interactions
- `run.sh` — tiny local development server launcher

No build step, framework, external runtime, or package installation required. Google Fonts are optional; the system falls back to local fonts if offline.
