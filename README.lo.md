<p align="center">
  <img src="https://img.shields.io/badge/version-2.5.3-blue.svg" alt="Version 2.5.3"/>
</p>

<h1 align="center">ntc 2.5.3</h1>

<p align="center">
  <b>Navigate · Toolkit · Center</b><br>
  ເຄື່ອງມືທີ່ເປັນປະໂຫຍດໃນເທີມິນອນຂອງທ່ານ ກັບ NTC
</p>

<p align="center">
  Windows · Linux · macOS · Android (ຜ່ານ Termux arm64)
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.th.md">ไทย</a> ·
  <b>ລາວ</b> ·
  <a href="README.zh.md">中文</a>
</p>

---

<p align="center">
  <img src="assets/ntc.gif" alt="ntc demo" width="700"/>
</p>

---

## ntc ແມ່ນຫຍັງ?

**ntc** ແມ່ນເຊລ ແລະ ຊຸດເຄື່ອງມືແບບໄບນາຣີດຽວສຳລັບທັງ workspace — *Navigate, Toolkit, Center* ລວມເຊລອັດສະລິຍະພ້ອມຈຸດເທເລພອດ, ຕົວສຳຫຼວດໄຟລ໌ ແລະ ມຸມມອງໄດເຣກທໍຣີ, ແອດິໂຕຣໃນຕົວ, ອາລິອາດມີພາຣາມິເຕີ ແລະ ຕົວຮັນງານ, ສະຄຣິບ `.ntc`, ຕົວຈັດການແພັກເກັດ, ຂໍ້ມູນ ແລະ ມອນິເຕີລະບົບ, ແລະ ບໍລິການເວັບໃນເຄື່ອງ (ໄຟລ໌, ແອດິໂຕຣ, ສະເປຣດຊີດ, XO ແລະ ໝາກຮຸກ, ສະໜາມທົດສອບເຄືອຂ່າຍ, ຕູ້ລະຫັດຜ່ານ ແລະ ອື່ນໆ) ຮອງຮັບ Windows, Linux, macOS ແລະ Termux ສີ່ພາສາ ເຮັດວຽກອອຟລາຍໄດ້ເຕັມທີ່

| ຄຳສັ່ງ | ໜ້າທີ່ |
| ------- | ------- |
| `tp` | ຈຸດບັນທຶກເທເລພອດ (ວາບ) |
| `ral` | ອາລິອາດທີ່ມີພາຣາມິເຕີ |
| `ran` | ຕົວຮັນງານ |
| `nfe` | ຕົວສຳຫຼວດໄຟລ໌ |
| `ne` | ໂປຣແກຣມແກ້ໄຂໃນຕົວ |
| `view` | ໂຄງສ້າງໄດເຣກທໍຣີພ້ອມຂະໜາດ, ຕົວກອງ ແລະ ຕົວຢ່າງໄຟລ໌ |
| `size` | ຂະໜາດໄຟລ໌ ແລະ ໂຟນເດີ |
| `sys` | ຕົວກວດກາລະບົບ |
| `spec` | ສະເປັກລະບົບ ແລະ ການໃຊ້ດິສ |
| `gosc` | ການນຳທາງຕໍ່ເນື່ອງ |
| `fake` | ຕົວສ້າງຂໍ້ມູນຈຳລອງ |
| `serve files` | ໃຫ້ບໍລິການໄດຣຟ໌ຂອງທ່ານຜ່ານອຸປະກອນ |
| `serve mycom` | ແດັສບອດເຄື່ອງ: CPU, ຫນ່ວຍຄວາມຈຳ, ດິສ, ໂປຣເຊສ, PATH, startup, env |
| `serve calmath` | ເຄື່ອງຄິດໄລ່: ຄະນິດ, encode, decode ແລະ ແປງຮູບແບບ |
| `serve igcare` | ຕົວແກ້ໄຂລາຍການ ignore/care: ບ່ອນເກັບສ່ວນກາງ ແລະ ໃນໂປຣເຈັກ, import/export |
| `serve deadlock` | ຕູ້ລະຫັດຜ່ານແບບເຂົ້າລະຫັດ ປົດລັອກດ້ວຍລະຫັດຫຼັກ |
| `serve tutorial` | ບົດຮຽນແບບແນະນຳໃນເບົາຣ໌ເຊີ; `--full` ລັນແຕ່ລະຂັ້ນໃນ lab ເທິງໜ້າເວັບ |
| `serve network` | ຕົວສ້າງຄຳຮ້ອງ: HTTP, ຄົ້ນຫາ DNS ແລະ ສະແກນພອດໃນເບົາຣ໌ເຊີ |
| `serve editor` | ເວັບແອດິໂຕຣ: ຕົວສຳຫຼວດ, ແທັບ, Monaco, ເທີມິນັລ ແລະ ທຸກໂໝດຂອງແອດິໂຕຣ |
| `serve xo` | ເກມ XO ຫົວຂໍ້ອະວະກາດ: Simple / Complex / SComplex, bot, ຫ້ອງອອນລາຍ 2–4 ຄົນ |
| `serve nsheet` | ເວັບສະເປຣດຊີດ (ທີມມືດແບບ Office): ເປີດ CSV/TSV/JSON/XLSX/XLS, ຈັດລຳດັບ, ກອງ, ສົ່ງອອກ; ບັນທຶກຕ້ອງໃຊ້ `--allow-write` |
| `serve ndoc` | ເວັບຕົວແກ້ໄຂເອກະສານ (ທີມມືດແບບ Office): ເປີດ/ສ້າງ DOCX/DOC/HTML/Markdown/TXT, ຈັດຮູບແບບຂໍ້ຄວາມ, ລາຍການ, ຕາຕະລາງ ແລະ ຮູບພາບ; ບັນທຶກຕ້ອງໃຊ້ `--allow-write` |

…ແລະ ອື່ນໆ

ພິມ `help` ເພື່ອເບິ່ງຂໍ້ມູນເພີ່ມເຕີມ

ພິມ `tutorial` ເພື່ອທົດລອງໃນແຊນບັອກຂອງ ntc

---

## ທາງລັດຂອງເຊລ

| ທາງລັດ | ໜ້າທີ່ |
| ------- | ------- |
| `!!` | ແທນດ້ວຍຄຳສັ່ງກ່ອນໜ້າ (`sudo !!`) |
| `{1..5}` | ຊ່ວງຕົວເລກ: `1 2 3 4 5` |
| `{1..9..3}` | ຊ່ວງຕົວເລກພ້ອມຂັ້ນ: `1 4 7` |
| `{a..e}` / `{A-Z}` | ຊ່ວງຕົວອັກສອນ |
| `{png,jpg,ico}` | ທາງເລືອກຫຼາຍຄ່າ; ແຕ່ລະຄ່າຈະກາຍເປັນຄຳສັ່ງແຍກ |
| `Alt+.` | ໃສ່ອາກິວເມັນສຸດທ້າຍຂອງຄຳສັ່ງກ່ອນໜ້າ |
| `cd -` | ກັບໄປຫາໄດເຣກທໍຣີກ່ອນໜ້າ |

```bash
sudo !!                       # ເຮັດຄຳສັ່ງກ່ອນໜ້າຄືນດ້ວຍ sudo
rmf *.{tmp,log}               # rmf *.tmp ; rmf *.log
mkd pdir/shiyan{1..3}         # ສ້າງ shiyan1, shiyan2 ແລະ shiyan3
cp report.{md,pdf} backup/    # ສອງຄຳສັ່ງ cp, ໜຶ່ງໄຟລ໌ຕໍ່ຄັ້ງ
```

`ntc` ຈະພິມແຖວທີ່ຖືກຂຽນຄືນ (`↳ …`) ກ່ອນຮັນ `!!` ແລະ ກ່ອນຄຳສັ່ງທີ່ຂະຫຍາຍວົງເລັບແລ້ວເປັນອັນຕະລາຍ ເພື່ອໃຫ້ເຫັນສິ່ງທີ່ຈະເກີດຂຶ້ນ ພິມ `help expansion` ເພື່ອເບິ່ງຂໍ້ມູນອ້າງອີງທັງໝົດ

ຮູບແບບວົງເລັບດຽວກັນນີ້ໃຊ້ໄດ້ກັບຄຳສັ່ງແບບຄັ້ງດຽວທີ່ເອີ້ນຈາກນອກເຊລຂອງ ntc:
`ntc mkf file{1..10}` ຈະສ້າງສິບໄຟລ໌ bash ຈະຂະຫຍາຍວົງເລັບກ່ອນ ntc ເລີ່ມເຮັດວຽກ
ສ່ວນ cmd ຈະສົ່ງຕໍ່ມາແລະ ntc ເປັນຜູ້ຂະຫຍາຍ Windows PowerShell ຈະແປງກຸ່ມທີ່ບໍ່ໄດ້ໃສ່ຄຳພູດ
ເປັນ ScriptBlock ທີ່ເຂົ້າລະຫັດໄວ້ ແລ້ວ ntc ຈະຖອດລະຫັດກັບຄືນ ດັ່ງນັ້ນຄຳສັ່ງດຽວກັນຈຶ່ງໃຊ້ໄດ້ໃນ PowerShell ເຊັ່ນກັນ
ໃນ PowerShell ໃຫ້ໃສ່ຄຳພູດສຳລັບຮູບແບບທີ່ແຍກບໍ່ໄດ້ ຫຼື ຈະຖືກຕັດຖິ້ມ:
`ntc mkd 'pdir/{a,b}'` ແລະ ກຸ່ມທີ່ມີຂໍ້ຄວາມຕໍ່ທ້າຍ ເຊັ່ນ `ntc mkf 'file{1..10}.txt'`

---

## ມີຫຍັງໃໝ່

- `clear` ໃຊ້ໄດ້ແລ້ວໃນ Windows 7/8/8.1: console ລຸ້ນເກົ່າຖືກລຶບດ້ວຍ Win32 console API
  (ເຕີມຊ່ອງວ່າງໃສ່ screen buffer ແລ້ວຍ້າຍ cursor ກັບໄປຈຸດເລີ່ມຕົ້ນ ຄືກັບ `cls`)
  ແທນ VT escape sequence ທີ່ conhost ລຸ້ນເກົ່າບໍ່ສາມາດປະມວນຜົນໄດ້ ສ່ວນ Windows 10/11
  ແລະ ແພລດຟອມອື່ນຍັງໃຊ້ ANSI ຄືເກົ່າ
- `serve editor` ເປີດ editor TUI ໃນເບົາຣ໌ເຊີ: `ntceditor` ແບບ web UI
  ພ້ອມ explorer sidebar, ແທັບ Monaco, terminal xterm.js ທີ່ລັນ ntc shell
  ຝັງຕົວ ແລະ ໂໝດ Normal/Insert/Visual/Query/Command ໃຊ້ທີມ ntc ທີ່ເປີດຢູ່
  ຜູກກັບ `127.0.0.1:48765` ໂດຍເລີ່ມຕົ້ນ ປະຕິເສດການຂຽນ terminal ແລະ ການລັນຄຳສັ່ງ
  ເມື່ອຜູກກັບທີ່ຢູ່ທີ່ບໍ່ແມ່ນ loopback ແລະ ຮັບ `--auth user:pass` ໃນ Windows 7/8/8.1
  ທີ່ເປີດ editor TUI ບໍ່ໄດ້ `ne`/`nfe` ຈະແນະນຳໃຫ້ໃຊ້ `serve editor` ຫຼື `serve http-server`
- `serve xo` ເພີ່ມບໍລິການເກມ XO ຫົວຂໍ້ອະວະກາດ: Simple XO (3×3, 3 ຮຽງຕິດ),
  Complex XO (ກະດານ 5×5 ທີ່ຂະຫຍາຍເມື່ອວາງຊ່ອງຂອບ, 5 ຮຽງຕິດ) ແລະ SComplex XO
  (ມີດາວເຄາະ 3–5 ຊັ້ນສີ ແລະ ຂຸມດຳທີ່ສ້າງຈາກ seed ເປັນອຸປະສັກ ວາງໝາກບໍ່ໄດ້ ແລະ ຕັດແນວຮຽງ) ຮອງຮັບ PvP ໃນເຄື່ອງ,
  bot (Easy/Medium/Hard, Bot vs Bot), ຫ້ອງອອນລາຍ 2–4 ຄົນ (O/X/W/Z:
  Simple 2P=3; Complex/SComplex 2P=5, 3P=4, 4P=3), ຕັ້ງຄ່າໃນ `xo.db`
  ແລະ ສຽງ `fill.wav` / `win.wav` / `lose.wav`
- `serve nsheet` ເປີດ, ສ້າງ ແລະ ບັນທຶກ CSV/TSV/JSON/XLSX/XLS ໃນເວັບສະເປຣດຊີດ
  ທີມມືດແບບ Word/Excel ພ້ອມຕາຕະລາງສີຂາວສະຕາຍ Excel (ແຖວ 1 ເປັນຫົວຕາຕະລາງ, ສະແດງ
  ແຖວ 1..20 ແລະ ຖັນ A..J ລ່ວງໜ້າ, ແທັບ Home/Help ເທົ່ານັ້ນ; ຈັດລຳດັບ, ຄົ້ນຫາ,
  ເພີ່ມ/ລຶບແຖວ ແລະ ຖັນ, ສົ່ງອອກ CSV/JSON/Markdown); ຄ່າເລີ່ມຕົ້ນອ່ານຢ່າງດຽວ ຕ້ອງໃສ່ `--allow-write` ເພື່ອສ້າງ
  ເວີກບຸ໊ກ ແລະ ບັນທຶກທັງຫ້າຮູບແບບກັບບ່ອນເດີມ (ໄດ້ໄຟລ໌ XLSX/XLS ແທ້); `nsheet` ໃນ
  ເທີມິນັລຈະປະຕິເສດໃນ Windows 7/8/8.1 ແລະ ແນະນຳ `serve nsheet`
- `serve nsheet --allow-write` ເພີ່ມການແກ້ໄຂແບບ Excel: ເລືອກຊ່ວງດ້ວຍຄລິກ,
  Shift+ຄລິກ ຫຼື ລາກ ພ້ອມຂອບຊ່ວງທີ່ຊັດເຈນ ແລະ ຈຸດລາກສີຂຽວ; ລາກເຕີມຊຸດຕົວເລກ, ວັນທີ,
  ຂໍ້ຄວາມ+ຕົວເລກ ແລະ ຕົວອັກສອນ (`a, b` → `c, d … x, y, z`); ເຕີມລົງ/ຂວາ
  (`Ctrl+D`/`Ctrl+R`); ຄັດລອກ/ຕັດ/ວາງ ພ້ອມປັບອ້າງອີງ formula; undo/redo; formula
  ຄິດໄລ່ອັດຕະໂນມັດ (`SUM`, `AVERAGE`, `COUNTIF`, `SUMIF`, `IF`, `IFERROR`, `ROUND`,
  ຟັງຊັນຂໍ້ຄວາມ ແລະ ຄະນິດສາດ, `Σ Sum` ແລະ `ƒx Function…`); ຂະໜາດຟອນ,
  ຕົວໜາ/ອຽງ/ຂີດກົ້ນ, ສີຂໍ້ຄວາມ/ສີພື້ນ, ຈັດວາງ, Format as Table, ສະຫຼັບ gridlines
  ແລະ ສະຖິຕິການເລືອກ (Sum/Avg/Min/Max/Count). XLSX ບັນທຶກ formula ແລະ ຮູບແບບເຊນ;
  CSV, TSV ແລະ JSON ບັນທຶກ formula ທີ່ຄິດໄລ່ໃນ nsheet.
- `serve ndoc` ເພີ່ມເວັບຕົວແກ້ໄຂເອກະສານທີມມືດແບບ Word (ພອດເລີ່ມຕົ້ນ 38536): ເປີດ, ສ້າງ ແລະ ບັນທຶກ DOCX/DOC (Word ແບບເກົ່າ/RTF)/HTML/Markdown/TXT ພ້ອມຟອນ, ຂະໜາດຟອນ, ຕົວໜາ/ອຽງ/ຂີດກົ້ນ/ຂີດຂ້າ, ສີຂໍ້ຄວາມ ແລະ ໄຮລາຍ, ການຈັດວາງ, ຮູບແບບຫຍໍ້ໜ້າ, ລາຍການຈຸດ/ຕົວເລກພ້ອມການຍ່ອງ, ຕາຕະລາງ (ເພີ່ມ/ລຶບແຖວ ແລະ ຖັນ, ສະຫຼັບຫົວຕາຕະລາງ), ຮູບພາບ PNG/JPEG/GIF ຝັງໃນເອກະສານ (ປັບຂະໜາດ, ຂໍ້ຄວາມແທນ ແລະ ການຈັດວາງ), undo/redo, ຕົວແບ່ງໜ້າ ແລະ ການຈັດໜ້າກະດາດ A4/Letter. ຄ່າເລີ່ມຕົ້ນອ່ານຢ່າງດຽວ; `--allow-write` ເປີດໃຫ້ສ້າງ ແລະ ບັນທຶກກັບບ່ອນເດີມ. DOCX ແລະ HTML ຮັກສາຮູບແບບຄົບ, ສ່ວນ Markdown ແລະ TXT ຈະແຈ້ງຄຸນສົມບັດທີ່ຖືກຕັດຖິ້ມ. ໄຟລ໌ `.doc` ແບບໄບນາຣີເກົ່າສະແດງຜົນຄືກັບ Word: ການສືບທອດສະໄຕລ໌ຊີດ (ຟອນ, ຂະໜາດຟອນທົດສະນິຍົມ, ສີ RGB, ລະດັບຫົວຂໍ້), ໄລຍະຫ່າງ ແລະ ການຍ່ອງຫຍໍ້ໜ້າ, ຕາຕະລາງມີຮູບແບບ, ຮູບພາບຕາມຂະໜາດ PICF, ຟິນສາລະບານ/ໄຮເປີລິງກ໌/PAGEREF, ພາກ ແລະ ຫົວ/ທ້າຍໜ້າ, ເລກໜ້າ ແລະ ການແບ່ງໜ້າອັດຕະໂນມັດເປັນແຜ່ນແຍກ.
- prompt ສອງແຖວໃໝ່: `ntc [dir ~ (git)] [YYYY-MM-DD HH:MM]` ແລ້ວສັນຍາລັກ cursor
  ທີ່ຕັ້ງໄດ້ (ຄ່າເລີ່ມຕົ້ນ `> `); `config datetime ON|OFF` ເປີດ/ປິດເວລາ (ເລີ່ມຕົ້ນເປີດ)
  ແລະ `config curzor_symbol <1-6>` (`1=>` `2=$` `3=%` `4=#` `5=:!` `6=@`)
  `mode highperformance` ລະງັບ git ແລະ datetime ຊົ່ວຄາວໂດຍບໍ່ແກ້ `config.toml`;
  `mode normal` ລຶບການລະງັບ
- ຈັດການ config: `config reset` / `config restore` ແທນ `resetcg` / `restorecg`;
  `config backup [-f|--force]` ສ້າງ `config.toml.bak` (ຫຼື `config_N.toml.bak`);
  `config editor [key [value]|reset]` ເບິ່ງ/ແກ້ `editor.toml`; `config open` ແລະ
  `config show` ເໝືອນ `opencg` / `showcg`; `help config` ສະແດງຄົບພ້ອມ prefix `config`
- ອັບເດດຄຳສັ່ງ: ແມ່ແບບ `ne --init|--super file.ntc`; `scr` ລັນ `.sh`/`.zsh` ຜ່ານ
  bash/zsh ແລະ `.cmd`/`.ps1` ໃນ Windows ຜ່ານ cmd/PowerShell ພ້ອມປະຕິເສດໄຟລ໌ອື່ນທີ່ບໍ່ແມ່ນ
  `.ntc`; `arc zip` / `arc unzip`; `ignore show` / `care show`; ປ່ຽນຊື່
  `py_activate` → `py_venv`, `py_deactivate` → `py_devenv`; `wi -c <cmd> [-d <ວິນາທີ>] [-l]`
  ເຮັດວຽກຄື `watch` (ລັນທຸກ N ວິນາທີ, ຄ່າເລີ່ມຕົ້ນ 2, `-l` ຂຽນ `wi.log`, ຮັກສາ
  ແຖບເລື່ອນຂອງເທີມິນັລຫຼັງອອກ) ສ່ວນ `wi` ປົກກະຕິຍັງເຝົ້າໄຟລ໌; ຄຳແນະນຳເລີ່ມຕົ້ນເປັນສາມແຖວ ແລະ ອະທິບາຍ `TAB` / `SHIFT+TAB`

---

## ພາບໜ້າຈໍ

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

## ຕິດຕັ້ງ

### npm (ທຸກແພລດຟອມ)

```bash
npm install -g @nuengcoder/ntc
```

### pip (Windows x64 · Linux x64 · macOS x64 · macOS arm64)

```bash
pip install ntc-cli
```

ໝາຍເຫດ: pip wheel ເຜີຍແຜ່ສະເພາະສີ່ແພລດຟອມຂ້າງເທິງເທົ່ານັ້ນ
Android/Termux arm64 ແລະ Windows ARM64 ບໍ່ມີໃນ PyPI — ໃຫ້ໃຊ້ npm ຫຼື
ໄຟລ໌ໄບນາຣີຈາກ GitHub Release ແທນ

### ຊ່ອງທາງອື່ນ

- GitHub Releases — ໄຟລ໌ໄບນາຣີສຳເລັດຮູບສຳລັບທຸກແພລດຟອມທີ່ຮອງຮັບ:
  https://github.com/NuengCoder/ntc/releases
- ຕົວຕິດຕັ້ງ Windows — ເບິ່ງຕາຕະລາງຂ້າງລຸ່ມ
- Discord — ຄຳຖາມ, ຂໍ້ສະເໜີແລະ ຂ່າວການອອກເວີຊັນ:
  https://discord.gg/gpUxpVuyV

---

## ແພລດຟອມທີ່ຮອງຮັບ

| ແພລດຟອມ | npm | pip | GitHub Release | ໝາຍເຫດ |
| -------- | :-: | :-: | :------------: | -------- |
| Windows 10/11 x64 | yes | yes | yes | wheel `win_amd64` |
| Windows 10/11 ARM64 | yes | no | yes | ຍັງບໍ່ມີ pip wheel |
| Windows 7 x64 | yes | no | yes | ໃຊ້ຕົວຕິດຕັ້ງ / npm; ລາຍເຊັນຕ້ອງມີອັບເດດ SHA-2 KB4474419 + KB4490628 |
| Windows 7 ARM64 | yes | no | yes | ຕົວຕິດຕັ້ງ / npm ເທົ່ານັ້ນ |
| Linux x64 (glibc) | yes | yes | yes | wheel `manylinux_2_28` |
| Linux ARM64 (glibc) | yes | no | yes | ຍັງບໍ່ມີ pip wheel |
| macOS x64 | yes | yes | yes | `macosx_*_x86_64` |
| macOS ARM64 | yes | yes | yes | `macosx_*_arm64` |
| Android / Termux arm64 | yes | no | yes | ໃຊ້ asset ຂອງ Termux arm64 ຜ່ານ npm |

ຄຳອະທິບາຍ: yes = ຮອງຮັບ · no = ບໍ່ມີໃຫ້ໃຊ້

---

## ກວດສອບໄຟລ໌ດາວໂຫຼດ

ໄຟລ໌ຈາກ GitHub Release ທຸກໄຟລ໌ມີ `SHA256SUMS` ແລະ ລາຍເຊັນ sigstore ແບບ keyless (`.bundle`) ຈາກ `.github/workflows/sign-release.yml`. ສິ່ງນີ້ຢືນຢັນວ່າໄຟລ໌ມາຈາກ workflow GitHub Actions ຂອງ repo ນີ້ (ບໍ່ແມ່ນການແທນໂປຣແກຣມກວດໄວຣັສ). ໃຫ້ຣັນ workflow ນີ້ສຳລັບ tag ຫຼັງຈາກອັບໂຫຼດ asset ທີ່ບິລດເອງຄົບແລ້ວ (workflow ນີ້ຈະເຮັດວຽກເມື່ອເຜີຍແຜ່ release ນຳ).

```bash
# 1. ກວດ checksum
sha256sum -c SHA256SUMS        # macOS: shasum -a 256 -c SHA256SUMS

# 2. ກວດແຫຼ່ງທີ່ມາ
cosign verify-blob \
  --bundle ntc-v2.5.3-linux-x86_64.tar.gz.bundle \
  --certificate-identity-regexp 'https://github.com/NuengCoder/ntc/.*' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  ntc-v2.5.3-linux-x86_64.tar.gz
```

**macOS:** ໄຟລ໌ Mach-O ບໍ່ໄດ້ລົງນາມ ເພາະບໍ່ມີ Apple Developer ID ຫຼື notarization ແບບຟຣີ. ການດາວໂຫຼດຜ່ານ npm ແລະ curl ບໍ່ຕັ້ງ quarantine ຜູ້ໃຊ້ສ່ວນໃຫຍ່ຈຶ່ງບໍ່ເຫັນ Gatekeeper. ສຳລັບດາວໂຫຼດຜ່ານ browser ໃຫ້ໃຊ້ **System Settings → Privacy & Security → Open Anyway** (macOS 15+ ໄດ້ຍົກເລີກວິທີຄລິກຂວາແລ້ວ).

**Windows:** ໄຟລ໌ executable ບໍ່ໄດ້ລົງນາມ ເວັ້ນແຕ່ release notes ລະບຸວ່າມີລາຍເຊັນ SignPath Foundation. ກວດສອບດ້ວຍ `signtool verify /pa /v ntc.exe`. Authenticode ຊ່ວຍລຶບຂໍ້ຄວາມຜູ້ເຜີຍແຜ່ທີ່ບໍ່ຮູ້ຈັກ ແຕ່ບໍ່ຢຸດການກວດຫາໄວຣັສແບບ heuristic; ໃຫ້ໃຊ້ checksum ແລະ cosign ເມື່ອຕ້ອງຢືນຢັນແຫຼ່ງທີ່ມາ.

---

## ການໃຊ້ງານ

```bash
ntc
```

---

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.th.md">ไทย</a> ·
  <b>ລາວ</b> ·
  <a href="README.zh.md">中文</a>
</p>

<p align="center">
  <a href="https://github.com/NuengCoder/ntc">GitHub</a> ·
  <a href="https://github.com/NuengCoder/ntc/releases">Releases</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="https://discord.gg/gpUxpVuyV">Discord</a>
</p>
