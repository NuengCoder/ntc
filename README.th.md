<p align="center">
  <img src="https://img.shields.io/badge/version-2.5.3-blue.svg" alt="Version 2.5.3"/>
</p>

<h1 align="center">ntc 2.5.3</h1>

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

**ntc** คือเชลล์และชุดเครื่องมือแบบไบนารีเดียวสำหรับทั้ง workspace — *Navigate, Toolkit, Center* รวมเชลล์อัจฉริยะพร้อมจุดเทเลพอร์ต, ตัวสำรวจไฟล์และมุมมองไดเรกทอรี, เอดิเตอร์ในตัว, อะลิอัสแบบมีพารามิเตอร์และตัวรันงาน, สคริปต์ `.ntc`, ตัวจัดการแพ็กเกจ, ข้อมูลและมอนิเตอร์ระบบ และบริการเว็บในเครื่อง (ไฟล์, เอดิเตอร์, สเปรดชีต, XO และหมากรุก, สนามทดสอบเครือข่าย, ตู้รหัสผ่าน และอื่น ๆ) รองรับ Windows, Linux, macOS และ Termux สี่ภาษา ทำงานออฟไลน์ได้เต็มที่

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
| `serve editor` | เว็บเอดิเตอร์: ตัวสำรวจ, แท็บ, Monaco, เทอร์มินัล และทุกโหมดของเอดิเตอร์ |
| `serve xo` | เกม XO ธีมอวกาศ: Simple / Complex / SComplex, บอท, ห้องออนไลน์ 2–4 คน |
| `serve nsheet` | เว็บสเปรดชีต (ธีมมืดแบบ Office): เปิด CSV/TSV/JSON/XLSX/XLS, เรียง, กรอง, ส่งออก; บันทึกต้องใช้ `--allow-write` |
| `serve ndoc` | เว็บตัวแก้ไขเอกสาร (ธีมมืดแบบ Office): เปิด/สร้าง DOCX/DOC/HTML/Markdown/TXT, จัดรูปแบบข้อความ, รายการ, ตาราง และรูปภาพ; บันทึกต้องใช้ `--allow-write` |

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

- `clear` ใช้งานได้แล้วบน Windows 7/8/8.1: คอนโซลรุ่นเก่าถูกล้างด้วย Win32 console
  API (เติมช่องว่างทั้ง screen buffer แล้วย้ายเคอร์เซอร์กลับจุดเริ่มต้นเหมือน `cls`)
  แทน VT escape sequence ที่ conhost รุ่นเก่าประมวลผลไม่ได้ ส่วน Windows 10/11
  และแพลตฟอร์มอื่นยังใช้ ANSI เหมือนเดิม
- `serve editor` เปิด editor TUI ในเบราว์เซอร์: `ntceditor` แบบ web UI
  พร้อม explorer sidebar, แท็บ Monaco, terminal xterm.js ที่รัน ntc shell
  ฝังตัว และโหมด Normal/Insert/Visual/Query/Command ใช้ธีม ntc ที่เปิดอยู่
  ผูกกับ `127.0.0.1:48765` โดยดีฟอลต์ ปฏิเสธการเขียน terminal และการรันคำสั่ง
  เมื่อผูกกับที่อยู่ที่ไม่ใช่ loopback และรับ `--auth user:pass` บน Windows 7/8/8.1
  ที่เปิด editor TUI ไม่ได้ `ne`/`nfe` จะแนะนำให้ใช้ `serve editor` หรือ `serve http-server`
- `serve xo` เพิ่มบริการเกม XO ธีมอวกาศ: Simple XO (3×3, 3 เรียงติด),
  Complex XO (กระดาน 5×5 ที่ขยายเมื่อเล่นช่องขอบ, 5 เรียงติด) และ SComplex XO
  (มีดาวเคราะห์ 3–5 ชั้นสีและหลุมดำที่สร้างจาก seed เป็นสิ่งกีดขวาง วางหมากไม่ได้ และตัดแนวเรียง) รองรับ PvP
  ในเครื่อง, บอท (Easy/Medium/Hard, Bot vs Bot), ห้องออนไลน์ 2–4 คน
  (O/X/W/Z: Simple 2P=3; Complex/SComplex 2P=5, 3P=4, 4P=3), ตั้งค่าใน `xo.db`
  และเสียง `fill.wav` / `win.wav` / `lose.wav`
- `serve nsheet` เปิด สร้าง และบันทึก CSV/TSV/JSON/XLSX/XLS ในเว็บสเปรดชีตธีมมืด
  แบบ Word/Excel พร้อมกริดสีขาวสไตล์ Excel (แถว 1 เป็นหัวตาราง แสดงแถว 1..20 และคอลัมน์
  A..J ล่วงหน้า, แท็บ Home/Help เท่านั้น; เรียง, ค้นหา, เพิ่ม/ลบแถวและคอลัมน์, ส่งออก
  CSV/JSON/Markdown);
  ค่าเริ่มต้นเป็นอ่านอย่างเดียว ต้องใส่ `--allow-write` เพื่อสร้างเวิร์กบุ๊กและบันทึก
  ทั้งห้ารูปแบบกลับที่เดิม (ได้ไฟล์ XLSX/XLS จริง); `nsheet` ในเทอร์มินัลจะปฏิเสธบน
  Windows 7/8/8.1 และแนะนำ `serve nsheet`
- `serve nsheet --allow-write` เพิ่มการแก้ไขสไตล์ Excel: เลือกช่วงด้วยคลิก,
  Shift+คลิก หรือลาก พร้อมขอบช่วงที่ชัดเจนและจุดลากสีเขียว; ลากเติมชุดตัวเลข, วันที่,
  ข้อความ+ตัวเลข และตัวอักษร (`a, b` → `c, d … x, y, z`); เติมลง/ขวา
  (`Ctrl+D`/`Ctrl+R`); คัดลอก/ตัด/วางพร้อมปรับสูตรอ้างอิง; undo/redo; สูตรคำนวณ
  อัตโนมัติ (`SUM`, `AVERAGE`, `COUNTIF`, `SUMIF`, `IF`, `IFERROR`, `ROUND`,
  ฟังก์ชันข้อความและคณิตศาสตร์, `Σ Sum` และ `ƒx Function…`); ขนาดฟอนต์,
  ตัวหนา/เอียง/ขีดเส้นใต้, สีตัวอักษร/สีพื้น, การจัดแนว, Format as Table,
  สลับ gridlines และสถิติการเลือก (Sum/Avg/Min/Max/Count) XLSX บันทึกสูตรและ
  รูปแบบเซลล์; CSV, TSV และ JSON บันทึกสูตรที่คำนวณใหม่ใน nsheet
- `serve ndoc` เพิ่มเว็บตัวแก้ไขเอกสารธีมมืดแบบ Word (พอร์ตเริ่มต้น 38536): เปิด สร้าง และบันทึก DOCX/DOC (Word รุ่นเก่า/RTF)/HTML/Markdown/TXT พร้อมฟอนต์ ขนาดตัวอักษร ตัวหนา/เอียง/ขีดเส้นใต้/ขีดฆ่า สีตัวอักษรและไฮไลต์ การจัดแนว รูปแบบย่อหน้า รายการสัญลักษณ์/ตัวเลขพร้อมการย่อหน้า ตาราง (เพิ่ม/ลบแถวและคอลัมน์, สลับหัวตาราง) รูปภาพ PNG/JPEG/GIF ฝังในเอกสาร (ปรับขนาด ข้อความแทน และการจัดแนว) undo/redo ตัวแบ่งหน้า และเลย์เอาต์หน้ากระดาษ A4/Letter ค่าเริ่มต้นเป็นอ่านอย่างเดียว ต้องใส่ `--allow-write` เพื่อสร้างและบันทึกกลับที่เดิม; DOCX และ HTML เก็บรูปแบบครบ ส่วน Markdown และ TXT จะแจ้งคุณสมบัติที่ถูกตัดทิ้ง ไฟล์ `.doc` แบบไบนารีรุ่นเก่าแสดงผลเหมือน Word: การสืบทอดสไตล์ชีต (ฟอนต์ ขนาดตัวอักษรแบบทศนิยม สี RGB ระดับหัวเรื่อง), ระยะห่างและย่อหน้าของย่อหน้า, ตารางที่มีรูปแบบ, รูปภาพตามขนาด PICF, ฟิลด์สารบัญ/ไฮเปอร์ลิงก์/PAGEREF, ส่วนและหัว/ท้ายกระดาษ, เลขหน้า และการแบ่งหน้าอัตโนมัติเป็นแผ่นแยกกัน
- พรอมป์สองบรรทัดใหม่: `ntc [dir ~ (git)] [YYYY-MM-DD HH:MM]` แล้วสัญลักษณ์เคอร์เซอร์
  ที่ตั้งได้ (ค่าเริ่มต้น `> `); `config datetime ON|OFF` เปิด/ปิดเวลา (ค่าเริ่มต้นเปิด)
  และ `config curzor_symbol <1-6>` (`1=>` `2=$` `3=%` `4=#` `5=:!` `6=@`)
  `mode highperformance` ระงับ git และ datetime ชั่วคราวโดยไม่แก้ `config.toml`;
  `mode normal` ล้างการระงับ
- จัดการ config: `config reset` / `config restore` แทน `resetcg` / `restorecg`;
  `config backup [-f|--force]` สร้าง `config.toml.bak` (หรือ `config_N.toml.bak`);
  `config editor [key [value]|reset]` ดู/แก้ `editor.toml`; `config open` และ
  `config show` เทียบเท่า `opencg` / `showcg`; `help config` แสดงครบพร้อม prefix `config`
- อัปเดตคำสั่ง: เทมเพลต `ne --init|--super file.ntc`; `scr` รัน `.sh`/`.zsh` ผ่าน
  bash/zsh และ `.cmd`/`.ps1` บน Windows ผ่าน cmd/PowerShell โดยปฏิเสธไฟล์อื่นที่ไม่ใช่
  `.ntc`; `arc zip` / `arc unzip`; `ignore show` / `care show`; เปลี่ยนชื่อ
  `py_activate` → `py_venv`, `py_deactivate` → `py_devenv`; `wi -c <cmd> [-d <วินาที>] [-l]`
  ทำงานเหมือน `watch` (รันทุก N วินาที ค่าเริ่มต้น 2, `-l` เขียน `wi.log`, รักษา
  แถบเลื่อนของเทอร์มินัลหลังออก) ส่วน `wi` ธรรมดายังเฝ้าไฟล์; คำใบ้เริ่มต้นเป็นสามบรรทัดและอธิบาย `TAB` / `SHIFT+TAB`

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
  <img src="assets/serve_editor.png" alt="serve editor" width="32%">
  <img src="assets/serve_xo.png" alt="serve xo" width="32%">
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
  --bundle ntc-v2.5.3-linux-x86_64.tar.gz.bundle \
  --certificate-identity-regexp 'https://github.com/NuengCoder/ntc/.*' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  ntc-v2.5.3-linux-x86_64.tar.gz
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
