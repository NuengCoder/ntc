<p align="center">
  <img src="https://img.shields.io/badge/version-2.5.1-blue.svg" alt="Version 2.5.1"/>
</p>

<h1 align="center">ntc 2.5.1</h1>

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

ເຄື່ອງມື CLI ຫຼາຍຢ່າງລວມຢູ່ໃນ CLI ດຽວ ພ້ອມຄຳສັ່ງນຳທາງທີ່ໃຊ້ງ່າຍ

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

---

## ມີຫຍັງໃໝ່

- `serve` ແຕ່ລະບໍລິການມີ**ພອດເລີ່ມຕົ້ນຂອງຕົວເອງ** ແລະ ຜູກກັບ `127.0.0.1`
  (http-server 5080, files 5555, fake 6115, git 7124, igcare 9730, …)
  ຈະເຂົ້າເຖິງຈາກ LAN ໄດ້ກໍ່ຕໍ່ເມື່ອໃສ່ `--bind`
- `serve files` ພິມ log ພ້ອມ IP ຂອງ client ທຸກຄັ້ງທີ່ອັບໂຫຼດ ດາວໂຫຼດ ສ້າງໂຟນເດີ
  ປ່ຽນຊື່ ແລະ ລຶບ; `--quiet` / `--no-log` ປິດໄດ້
- `serve mycom --all` (ລວມ `sys --all` / `top --all`) ເພີ່ມລາຍການ GPU ແລະ
  ເຄືອຂ່າຍ Wi-Fi ປັດຈຸບັນໃນໜ້າເວັບ ລາຍງານຂໍ້ຄວາມ ແລະ JSON
- `txtf` ສະແດງຄ່າໃນ `.env` ເປັນ `NAME=******` ເມື່ອ ntc ບໍ່ໄດ້ລັນເປັນ root/admin
- `config env NAME=value` ໃຊ້ໄດ້ຄືກັບ `config env NAME value` ແລ້ວ
- `ntpkg` ຕິດຕັ້ງ **Docker Desktop** ເປັນ `docker`; ແພັກເກັດໄບນາຣີ CLI ເດີມ
  ກາຍເປັນ `docker-cli` ແລະ ເພີ່ມ `postman` ເຂົ້າໃນລາຍການແພັກເກັດ
- `serve <service> help` ສະແດງ flag ແລະ ຕົວຢ່າງຂອງບໍລິການນັ້ນ (hinter ເຕີມ `help`
  ຫຼັງຊື່ບໍລິການທຸກອັນ)
- hinter ຂອງ `git` ເຕີມ flag ໃຫ້ `branch`, `switch`, `log`, `reset` ແລະ `remote`
  ແລະ `git log <flags>` ເອີ້ນ git ຕົວຈິງແລ້ວ
- `serve mycom` ເປັນແດັສບອດເຄື່ອງທີ່ມີແຖບນຳທາງດ້ານຊ້າຍ (**Sys**, **Pid**,
  **This machine**, **User path**, **System path**, **Startup**, **Env**);
  `--allow-edit` ປົດລັອກການແກ້ໄຂ startup ສ່ວນການແກ້ PATH ຕ້ອງມີສິດ admin/root ນຳ
- `serve calmath` ເອີ້ນເອນຈິນຄະນິດຂອງ shell ໃນເບົາຣ໌ເຊີ ແລະ encode, decode ຫຼື ແປງຮູບແບບໄດ້
- `serve igcare` ແກ້ໄຂລາຍການ ignore/care ຂອງທັງສອງບ່ອນເກັບໄດ້ໃນເບົາຣ໌ເຊີ ພ້ອມ import/export
  ໄຟລ໌ `.ntc.igcare` ໂດຍ `--allow-edit` (loopback ເທົ່ານັ້ນ) ໃຊ້ເພີ່ມ ແລະ ລຶບລາຍການ
- `serve deadlock` ປົດລັອກຕູ້ລະຫັດຜ່ານແບບເຂົ້າລະຫັດໃນເບົາຣ໌ເຊີ ລະຫັດຫຼັກຢູ່ໃນແທັບເທົ່ານັ້ນ
  ແລະ ສົ່ງໄປກັບທຸກຄຳຮ້ອງຂໍ ສ່ວນທີ່ຢູ່ທີ່ຟັງຈຳກັດ loopback ເທົ່ານັ້ນ
- `serve tutorial` ອ່ານບົດຮຽນແບບແນະນຳໃນເບົາຣ໌ເຊີ ທັງເປົ້າໝາຍຂອງແຕ່ລະຂັ້ນ ຄຳສັ່ງທີ່ຕ້ອງພິມ
  ຄຳແນະນຳ ແລະ ຄຳສັ່ງເພີ່ມ ພ້ອມກະກຽມ sandbox ໃຫ້ `tutorial` ໃນ terminal ໃຊ້ ຄວາມຄືບໜ້າເກັບໄວ້ໃນແທັບ
- `serve tutorial --full` ເພີ່ມແຜງ lab ທີ່ລັນແຕ່ລະຂັ້ນໃນໜ້າເວັບໄດ້ເລີຍ (loopback ເທົ່ານັ້ນ)
  ພ້ອມຄຳແນະນຳ ຂ້າມຂັ້ນ ແລະ ເລີ່ມໃໝ່ ໂດຍໃຊ້ລາຍການອະນຸຍາດຊຸດດຽວກັບບົດຮຽນໃນ terminal
- `serve network` ເປັນຕົວສ້າງຄຳຮ້ອງແບບ Postman (method, URL, params, headers, auth, body, timeout)
  ພ້ອມໜ້າເບິ່ງຜົນຕອບ ແລະ ກັອບປີ້ເປັນ cURL; ໜ້າດຽວກັນຍັງຄົ້ນຫາ DNS ແລະ ສະແກນພອດໄດ້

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
  <img src="assets/serve_git.png" alt="serve git" width="32%">
  <img src="assets/serve_arc.png" alt="serve arc" width="32%">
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
  --bundle ntc-v2.5.1-linux-x86_64.tar.gz.bundle \
  --certificate-identity-regexp 'https://github.com/NuengCoder/ntc/.*' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  ntc-v2.5.1-linux-x86_64.tar.gz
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
  <a href="CHANGELOG.md">Changelog</a>
</p>
