<p align="center">
  <img src="https://img.shields.io/badge/version-2.5.2-blue.svg" alt="Version 2.5.2"/>
</p>

<h1 align="center">ntc 2.5.2</h1>

<p align="center">
  <b>Navigate · Toolkit · Center</b><br>
  เครื่องมือที่มีประโยชน์ในเทอร์มินัลของคุณ ด้วย NTC
</p>

<p align="center">
  Windows · Linux · macOS · Android (ผ่าน Termux arm64)
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <b>ไทย</b> ·
  <a href="README.lo.md">ລາວ</a> ·
  <a href="README.zh.md">中文</a>
</p>

---

<p align="center">
  <img src="assets/ntc.gif" alt="ntc demo" width="700"/>
</p>

---

## ntc คืออะไร?

เครื่องมือ CLI หลากหลายรวมไว้ใน CLI เดียว พร้อมคำสั่งนำทางที่ใช้งานง่าย

| คำสั่ง | สิ่งที่ทำ |
| ------ | --------- |
| `tp` | จุดบันทึกเทเลพอร์ต (วาร์ป) |
| `ral` | อะลิอัสแบบมีพารามิเตอร์ |
| `ran` | ตัวรันงาน |
| `nfe` | ตัวสำรวจไฟล์ |
| `ne` | โปรแกรมแก้ไขในตัว |
| `view` | แผนผังไดเรกทอรีพร้อมขนาด ตัวกรอง และตัวอย่างไฟล์ |
| `size` | ขนาดไฟล์และโฟลเดอร์ |
| `sys` | ตัวตรวจสอบระบบ |
| `spec` | สเปกระบบและการใช้พื้นที่ดิสก์ |
| `gosc` | การนำทางต่อเนื่อง |
| `fake` | ตัวสร้างข้อมูลจำลอง |
| `serve files` | ให้บริการไดรฟ์ของคุณผ่านอุปกรณ์ |
| `serve mycom` | แดชบอร์ดเครื่อง: CPU, หน่วยความจำ, ดิสก์, โปรเซส, PATH, สตาร์ทอัป, env |
| `serve calmath` | เครื่องคิดเลข: คณิต, เข้ารหัส, ถอดรหัส และแปลงรูปแบบ |
| `serve igcare` | ตัวแก้ไขรายการ ignore/care: ที่เก็บส่วนกลางและในโปรเจกต์ พร้อม import/export |
| `serve deadlock` | ตู้รหัสผ่านแบบเข้ารหัส ปลดล็อกด้วยรหัสหลัก |
| `serve tutorial` | บทเรียนแบบแนะนำในเบราว์เซอร์; `--full` รันแต่ละขั้นได้ใน lab บนหน้าเว็บ |
| `serve network` | ตัวสร้างคำขอ: HTTP, ค้นหา DNS และสแกนพอร์ตในเบราว์เซอร์ |

…และอื่น ๆ อีกมากมาย

พิมพ์ `help` เพื่อดูข้อมูลเพิ่มเติม

พิมพ์ `tutorial` เพื่อทดลองแซนด์บ็อกซ์ของ ntc

---

## ทางลัดของเชลล์

| ทางลัด | สิ่งที่ทำ |
| ------ | --------- |
| `!!` | ใช้คำสั่งก่อนหน้าแทน (`sudo !!`) |
| `{1..5}` | ช่วงตัวเลข: `1 2 3 4 5` |
| `{1..9..3}` | ช่วงตัวเลขพร้อมก้าว: `1 4 7` |
| `{a..e}` / `{A-Z}` | ช่วงตัวอักษร |
| `{png,jpg,ico}` | ตัวเลือกหลายค่า; แต่ละค่าจะกลายเป็นคำสั่งแยก |
| `Alt+.` | แทรกอาร์กิวเมนต์สุดท้ายของคำสั่งก่อนหน้า |
| `cd -` | กลับไปยังไดเรกทอรีก่อนหน้า |

```bash
sudo !!                       # ทำคำสั่งก่อนหน้าซ้ำด้วย sudo
rmf *.{tmp,log}               # rmf *.tmp ; rmf *.log
mkd pdir/shiyan{1..3}         # สร้าง shiyan1, shiyan2 และ shiyan3
cp report.{md,pdf} backup/    # คำสั่ง cp สองคำสั่ง ไฟล์ละหนึ่งครั้ง
```

`ntc` จะพิมพ์บรรทัดที่ถูกเขียนใหม่ (`↳ …`) ก่อนรัน `!!` และก่อนคำสั่งที่ขยายวงเล็บปีกกาแล้วเป็นคำสั่งอันตราย เพื่อให้เห็นสิ่งที่จะเกิดขึ้น พิมพ์ `help expansion` เพื่อดูข้อมูลอ้างอิงทั้งหมด

ไวยากรณ์วงเล็บปีกกาเดียวกันใช้ได้กับคำสั่งแบบครั้งเดียวที่เรียกจากภายนอกเชลล์ของ ntc ด้วย:
`ntc mkf file{1..10}` จะสร้างสิบไฟล์ bash จะขยายวงเล็บก่อนที่ ntc จะเริ่มทำงาน
ส่วน cmd จะส่งต่อมาและ ntc เป็นผู้ขยาย Windows PowerShell จะแปลงกลุ่มที่ไม่ได้ใส่เครื่องหมายคำพูด
เป็น ScriptBlock ที่เข้ารหัสไว้ แล้ว ntc จะถอดรหัสกลับมา คำสั่งเดียวกันจึงใช้ได้ใน PowerShell เช่นกัน
ใน PowerShell ให้ใส่เครื่องหมายคำพูดสำหรับรูปแบบที่แยกวิเคราะห์ไม่ได้หรือจะถูกตัดทิ้ง:
`ntc mkd 'pdir/{a,b}'` และกลุ่มที่มีข้อความต่อท้าย เช่น `ntc mkf 'file{1..10}.txt'`

---

## มีอะไรใหม่

- `open <path>` เปิดโฟลเดอร์ใน file manager เปิดหน้าเว็บ รูป วิดีโอ เอกสาร
  ไฟล์บีบอัด และโปรแกรมด้วยโปรแกรมดีฟอลต์ของระบบ และเปิดไฟล์อื่น ทั้งไฟล์ข้อความ
  ซอร์สโค้ด หรือนามสกุลที่ไม่รู้จัก ด้วย editor ของ ntc และ `open -e` (`--edit`)
  บังคับให้เปิดทุกไฟล์ด้วย editor พิมพ์ `index.html`, `src/` หรือ `"my notes.md"`
  ตรง ๆ ก็ได้ บน Windows ตัวติดตั้งจะเพิ่ม ntc ไว้ในรายการ **Open with** ของ Explorer
- target ของ `ran` กำหนด `os = ["windows"]` หรือ `os = ["linux@arch"]` ได้
  ทำให้ `NTCRANFILE` ไฟล์เดียวปล่อยงานได้ทุกแพลตฟอร์ม target ที่ไม่ตรงกับเครื่องนี้
  จะถูกปฏิเสธ dependency ที่ไม่เกี่ยวข้องจะถูกข้ามทั้ง subtree และ `ran check`
  รายงานชื่อแพลตฟอร์มหรือดิสโทรที่พิมพ์ผิด
- `rmf *` ถามสองครั้ง: ยืนยันการลบไฟล์ที่แสดงไว้ แล้วถามอีกครั้งว่า "แน่ใจหรือไม่"
  ส่วนการระบุไฟล์เดียวชื่อยังลบได้โดยไม่ถาม
- `rnmf` และ `rnmd` รองรับชื่อที่มีช่องว่าง: ใช้ `*` หลายตัวและชุดนามสกุล
  `{mp3,mp4}` ได้ทั้งสองฝั่ง และ `rnmf -s " " -rp "_" -e "{mp3,mp4}"`
  เขียนชื่อใหม่ในที่ได้เลย
- `ndb er` สร้าง ER diagram แบบไฟล์เดียว `<db>.er.html` ไว้ข้างฐานข้อมูล
  (ลากการ์ดได้ ไฮไลต์ foreign key) ส่วน `serve ndb` แสดง diagram เดียวกัน
  ในเบราว์เซอร์โดยไม่ต้องเขียนไฟล์
- `serve` แต่ละบริการมี**พอร์ตดีฟอลต์ของตัวเอง**และผูกกับ `127.0.0.1`
  (files 5555, http-server 5080, git 7124, igcare 9730, …)
  จะเข้าถึงจาก LAN ได้เมื่อใส่ `--bind` เท่านั้น
- `serve files` พิมพ์ log พร้อม IP ของไคลเอนต์ทุกครั้งที่ถ่ายโอนหรือจัดการไฟล์
  `--quiet` / `--no-log` ปิดได้
- `serve <service> help` แสดงแฟล็กและตัวอย่างของบริการนั้น และ hinter เติม `help`
  หลังชื่อบริการทุกตัว
- `ntpkg` ติดตั้ง **Docker Desktop** ในชื่อ `docker` (แพ็กเกจ CLI แบบเดิมเปลี่ยนเป็น
  `docker-cli`) และเพิ่ม `postman` เข้าในรายการ
- hinter ของ `git` เติมแฟล็กให้ `branch`, `switch`, `log`, `reset` และ `remote`
  และ `git log <flags>` เรียก git จริงแล้ว
- `serve` มีบริการใหม่หลายตัว: `mycom` (แดชบอร์ดเครื่อง), `network` (สนามทดสอบแบบ
  Postman), `tutorial --full` (เทอร์มินัลจริงในหน้าเว็บ), `deadlock` (ตู้รหัสผ่านใน
  เบราว์เซอร์), `igcare` (ตัวแก้ไขรายการ ignore/care) และ `calmath` (คำนวณและแปลงรูปแบบ)
- `ran add <target> -c "cmd"` สร้าง target และอัปเดตเฉพาะ flag ที่ส่งมา
  (`-d`, `-os`, `-g`, `-b`) และ `ran edit <target>` ทำเหมือนกันกับ target
  ที่มีอยู่แล้ว ความคิดเห็นใน ranfile แบบ TOML ยังอยู่
- `todo append <n> "text"` ต่อข้อความท้ายงาน N และ `!` หรือ `!!` ท้ายข้อความ
  จะตั้งลำดับความสำคัญของงาน
- `enhash` เพิ่ม `crc` (CRC-32 เป็น hex 8 ตัว) และ `ck` (POSIX `cksum`)
  ส่วน `fake` เพิ่มชนิด `hash_ck`
- นอก ntc shell `ntc tp` พิมพ์เฉพาะพาธที่เลือก ส่วน `ntc gos` / `ntc gosc`
  พิมพ์พาธหลังเมนูและไม่แสดง tree ดังนั้น `cd "$(ntc tp work)"` ใช้ได้
  เมื่อ clipboard ใช้ไม่ได้ `ntc pathcp` จะพิมพ์พาธ
- การบันทึก config ปลอดภัยขึ้น: เขียนล้มเหลวไม่ทำให้ `config.toml` ขาด
  ไฟล์ที่เสียถูกเก็บเป็น `config.toml.corrupt-<stamp>` และ `ntconfig.toml`
  ที่เสียจะไม่ถูกแทนที่
- `help --category` (`help -c`) จัดกลุ่มคำสั่งตามหมวด — เครือข่าย, การนำทาง,
  ไฟล์, รัน/alias, พาธ/config, ค้นหา, ข้อความ และอื่น ๆ — ส่วน `help` ยังเป็น
  รายการสั้นและ `help --all` ยังเป็นคู่มือฉบับเต็ม หัวข้อหมวดแปลครบทั้งสี่ภาษา
- `txtf`, `txtc`, `view` และ `viewf` รับ `--betw A[:B]` ด้วยรูปแบบเดียวกับ
  `betw` (บรรทัดเดียว, `f/s/h`, `l/g/e`, `m`, `fm/mf`, `ml/lm`, `10p`, …)
  และ `txtc` รับ `--head` กับ `--tail` ด้วย
- `ui normal|modern` สลับอักขระ UI: `ui normal` (ดีฟอลต์) ใช้ ASCII อย่างง่าย
  (`|--`, `+`, `=`, `|`, spinner `|/-\`) ส่วน `ui modern` ใช้อักขระวาดกรอบเต็มรูปแบบ

---

## ภาพหน้าจอ

<p align="center">
  <img src="assets/before_tp.png" alt="tp before" width="32%">
  <img src="assets/after_tp.png" alt="tp after" width="32%">
  <img src="assets/ral_info.png" alt="ral info" width="32%">
</p>

<p align="center">
  <img src="assets/after_ral.png" alt="ral after" width="32%">
  <img src="assets/ran_info.png" alt="ran info" width="32%">
  <img src="assets/after_ran.png" alt="ran after" width="32%">
</p>

<p align="center">
  <img src="assets/nfe.png" alt="nfe file explorer" width="32%">
  <img src="assets/ne.png" alt="ne editor" width="32%">
  <img src="assets/sys.png" alt="sys system monitor" width="32%">
</p>

<p align="center">
  <img src="assets/spec.png" alt="spec specs and disks" width="32%">
  <img src="assets/view_and_size.png" alt="view --size" width="32%">
  <img src="assets/view.png" alt="view directory tree" width="32%">
</p>

<p align="center">
  <img src="assets/serve.png" alt="serve services" width="32%">
  <img src="assets/serve_files.png" alt="serve files" width="32%">
  <img src="assets/serve_httpserver.png" alt="serve files HTTP server" width="32%">
</p>

<p align="center">
  <img src="assets/serve_chess.png" alt="serve chess" width="32%">
  <img src="assets/serve_git.png" alt="serve git" width="32%">
  <img src="assets/serve_arc.png" alt="serve arc" width="32%">
</p>

<p align="center">
  <img src="assets/serve_theme.png" alt="serve theme" width="32%">
  <img src="assets/serve_fake.png" alt="serve fake" width="32%">
  <img src="assets/serve_backup.png" alt="serve backup" width="32%">
</p>

---

## ติดตั้ง

### npm (ทุกแพลตฟอร์ม)

```bash
npm install -g @nuengcoder/ntc
```

### pip (Windows x64 · Linux x64 · macOS x64 · macOS arm64)

```bash
pip install ntc-cli
```

หมายเหตุ: pip wheel เผยแพร่เฉพาะสี่แพลตฟอร์มข้างต้นเท่านั้น
Android/Termux arm64 และ Windows ARM64 ไม่มีบน PyPI — ให้ใช้ npm หรือ
ไฟล์ไบนารีจาก GitHub Release แทน

### ช่องทางอื่น

- GitHub Releases — ไฟล์ไบนารีสำเร็จรูปสำหรับทุกแพลตฟอร์มที่รองรับ:
  https://github.com/NuengCoder/ntc/releases
- ตัวติดตั้ง Windows — ดูตารางด้านล่าง
- Discord — คำถาม ข้อเสนอแนะ และข่าวการอัปเดต:
  https://discord.gg/gpUxpVuyV

---

## แพลตฟอร์มที่รองรับ

| แพลตฟอร์ม | npm | pip | GitHub Release | หมายเหตุ |
| --------- | :-: | :-: | :------------: | -------- |
| Windows 10/11 x64 | yes | yes | yes | wheel `win_amd64` |
| Windows 10/11 ARM64 | yes | no | yes | ยังไม่มี pip wheel |
| Windows 7 x64 | yes | no | yes | ใช้ตัวติดตั้ง / npm; ลายเซ็นต้องมีอัปเดต SHA-2 KB4474419 + KB4490628 |
| Windows 7 ARM64 | yes | no | yes | ตัวติดตั้ง / npm เท่านั้น |
| Linux x64 (glibc) | yes | yes | yes | wheel `manylinux_2_28` |
| Linux ARM64 (glibc) | yes | no | yes | ยังไม่มี pip wheel |
| macOS x64 | yes | yes | yes | `macosx_*_x86_64` |
| macOS ARM64 | yes | yes | yes | `macosx_*_arm64` |
| Android / Termux arm64 | yes | no | yes | ใช้ asset ของ Termux arm64 ผ่าน npm |

คำอธิบาย: yes = รองรับ · no = ไม่มีให้ใช้

---

## ตรวจสอบไฟล์ที่ดาวน์โหลด

ไฟล์จาก GitHub Release ทุกไฟล์มี `SHA256SUMS` และลายเซ็น sigstore แบบ keyless (`.bundle`) จาก `.github/workflows/sign-release.yml` ช่วยยืนยันว่าไฟล์มาจาก workflow GitHub Actions ของ repo นี้ (ไม่ใช่การแทนที่โปรแกรมแสกนไวรัส) ให้รัน workflow นี้สำหรับ tag หลังจากอัปโหลด asset ที่ build เองครบแล้ว (workflow นี้จะทำงานเมื่อเผยแพร่ release ด้วย)

```bash
# 1. ตรวจสอบ checksum
sha256sum -c SHA256SUMS        # macOS: shasum -a 256 -c SHA256SUMS

# 2. ตรวจสอบแหล่งที่มา
cosign verify-blob \
  --bundle ntc-v2.5.2-linux-x86_64.tar.gz.bundle \
  --certificate-identity-regexp 'https://github.com/NuengCoder/ntc/.*' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  ntc-v2.5.2-linux-x86_64.tar.gz
```

**macOS:** ไฟล์ Mach-O ไม่ได้ลงนาม เพราะไม่มี Apple Developer ID หรือ notarization แบบฟรี ดาวน์โหลดผ่าน npm และ curl จะไม่ตั้งค่า quarantine ผู้ใช้ส่วนใหญ่จึงไม่เห็น Gatekeeper สำหรับการดาวน์โหลดผ่านเบราว์เซอร์ ให้ใช้ **System Settings → Privacy & Security → Open Anyway** (macOS 15+ ได้ยกเลิกวิธีกดคลิกขวาแล้ว)

**Windows:** ไฟล์ executable ไม่ได้ลงนาม เว้นแต่ release notes จะระบุว่ามีลายเซ็น SignPath Foundation ตรวจสอบได้ด้วย `signtool verify /pa /v ntc.exe` Authenticode ช่วยลบข้อความผู้เผยแพร่ที่ไม่รู้จัก แต่ไม่หยุดการตรวจหาไวรัสแบบ heuristic ให้ใช้ checksum และ cosign เมื่อต้องการยืนยันแหล่งที่มา

---

## การใช้งาน

```bash
ntc
```

---

<p align="center">
  <a href="README.md">English</a> ·
  <b>ไทย</b> ·
  <a href="README.lo.md">ລາວ</a> ·
  <a href="README.zh.md">中文</a>
</p>

<p align="center">
  <a href="https://github.com/NuengCoder/ntc">GitHub</a> ·
  <a href="https://github.com/NuengCoder/ntc/releases">Releases</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="https://discord.gg/gpUxpVuyV">Discord</a>
</p>
