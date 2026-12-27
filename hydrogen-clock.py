import time

H = 1_420_405_751.768   # hydrogen waves per old second
ZERO = 1_798_329_600    # 2026-12-27 00:00 UTC

while True:
    ticks = int((time.time() - ZERO) * H)
    print(f"\r.rtime  {ticks >> 32:04X}", end="", flush=True)
    time.sleep(0.5)
