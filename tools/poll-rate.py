#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Farenin saniyede kaç konum raporu gönderdiğini ölçer: scripti çalıştır, 5 sn boyunca fareyi hızlıca daire çiz.
import glob, struct, sys, time, select
NAMES = ("Telink MS963WB Mouse", "havit-hold virtual mouse")
def find():
    for d in glob.glob("/sys/class/input/event*/device/name"):
        if open(d).read().strip() in NAMES:
            return "/dev/input/" + d.split("/")[4]
path = find()
if not path: sys.exit("Fare bulunamadı")
f = open(path, "rb", buffering=0)
print("Ölçüm başladı: 5 sn fareyi hızlıca hareket ettir (", path, ")")
end = time.time() + 5; syn = 0; t0 = None
while time.time() < end:
    if not select.select([f], [], [], 0.2)[0]: continue
    d = f.read(24)
    t, code = struct.unpack("HH", d[16:20])
    if t == 0 and code == 0:
        syn += 1
        if t0 is None: t0 = time.time()
dt = max(time.time() - (t0 or time.time()), 0.001)
print(f"Yaklaşık {syn/ max(5-0.0,1):.0f} rapor/sn (en yüksek değer ~ gerçek hız; yavaş hareket ettirirsen düşük çıkar)")
