# spans.py ROWFILE x0 [lo hi gap]: capsule spans per frame from `fa row` output (frame t v...).
# A pixel is background when lo <= luma <= hi (default 35..41); spans are runs split by >= gap (default 3) background pixels.
# Prints: frame, t ms, then start-end (width) of each span in window x.
import sys
f, x0 = sys.argv[1], int(sys.argv[2])
lo, hi, gap = (int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5])) if len(sys.argv) > 5 else (35, 41, 3)
for line in open(f):
    p = line.split(); k, t, v = p[0], float(p[1]), list(map(int, p[2:]))
    bg = [lo <= x <= hi for x in v]
    spans, i, n = [], 0, len(v)
    while i < n:
        if bg[i]: i += 1; continue
        j = i
        while j < n:
            if bg[j] and all(bg[j:j + gap]): break
            j += 1
        spans.append((x0 + i, x0 + j - 1)); i = j
    spans = [s for s in spans if s[1] - s[0] >= 4]
    print(f'{k:>4} {t:7.1f} ' + ' '.join(f'{a}-{b}({b - a + 1})' for a, b in spans))
