<p align="center">
  <img src="https://img.shields.io/badge/version-2.5.3-blue.svg" alt="Version 2.5.3"/>
</p>

<h1 align="center">ntc 2.5.3</h1>

<p align="center">
  <b>Navigate · Toolkit · Center</b><br>
  在终端中使用的实用工具，尽在 NTC。
</p>

<p align="center">
  Windows · Linux · macOS · Android（通过 Termux arm64）
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.lo.md">ລາວ</a> ·
  <b>中文</b>
</p>

---

<p align="center">
  <img src="assets/ntc.gif" alt="ntc demo" width="700"/>
</p>

---

## 什么是 ntc？

**ntc** 是面向整个工作区的单二进制 shell 与工具集——*Navigate、Toolkit、Center*。它把智能 shell 与传送保存点、文件浏览器和目录视图、内置编辑器、带参数的别名与任务运行器、`.ntc` 脚本、包管理器、系统信息与监控，以及一组本地浏览器服务（文件、编辑器、电子表格、XO 与国际象棋、网络实验台、密码库等）集于一身。支持 Windows、Linux、macOS 与 Termux，提供四种语言，完全离线。

| 命令 | 功能 |
| ---- | ---- |
| `tp` | 传送保存点 |
| `ral` | 带参数的别名 |
| `ran` | 任务运行器 |
| `nfe` | 文件浏览器 |
| `ne` | 内置编辑器 |
| `view` | 带大小、过滤和文件预览的目录树 |
| `size` | 文件和文件夹大小 |
| `sys` | 系统监视器 |
| `spec` | 系统规格与磁盘使用情况 |
| `gosc` | 连续导航 |
| `fake` | 模拟数据生成器 |
| `serve files` | 通过你的设备共享自己的硬盘 |
| `serve mycom` | 机器仪表盘：CPU、内存、磁盘、进程、PATH、启动项、环境变量 |
| `serve calmath` | 计算器：数学、编码、解码与格式转换 |
| `serve igcare` | 忽略/关照列表编辑器：全局与项目存储，可导入导出 |
| `serve deadlock` | 加密密码库，用主密码解锁 |
| `serve tutorial` | 浏览器中的引导课程；`--full` 打开一个真实终端来完成步骤 |
| `serve network` | 网络实验台：HTTP、DNS、端口与网页扫描、ping/trace、传输、邮件、外部工具 |
| `serve editor` | 网页编辑器：资源管理器、标签页、Monaco、终端与编辑器的全部模式 |
| `serve xo` | 太空主题 XO 游戏：Simple / Complex / SComplex、机器人、2–4 人在线房间 |
| `serve nsheet` | 电子表格网页界面（Office 风格深色主题）：打开 CSV/TSV/JSON/XLSX/XLS，排序、筛选、导出；保存需 `--allow-write` |
| `serve ndoc` | 文档编辑器网页界面（Office 风格深色主题）：打开/新建 DOCX/DOC/HTML/Markdown/TXT，设置字体、列表、表格和图片；保存需 `--allow-write` |

……以及更多。

输入 `help` 查看更多信息。

输入 `tutorial` 试用 ntc 沙盒。

---

## Shell 快捷方式

| 快捷方式 | 作用 |
| -------- | ---- |
| `!!` | 替换为上一条命令（`sudo !!`） |
| `{1..5}` | 数字范围：`1 2 3 4 5` |
| `{1..9..3}` | 带步长的数字范围：`1 4 7` |
| `{a..e}` / `{A-Z}` | 字符范围 |
| `{png,jpg,ico}` | 多选值；每个值都会变成单独的命令 |
| `Alt+.` | 插入上一条命令的最后一个参数 |
| `cd -` | 跳回上一个目录 |

```bash
sudo !!                       # 用 sudo 重复上一条命令
rmf *.{tmp,log}               # rmf *.tmp ; rmf *.log
mkd pdir/shiyan{1..3}         # 创建 shiyan1、shiyan2 和 shiyan3
cp report.{md,pdf} backup/    # 两条 cp 命令，每个文件一条
```

`ntc` 会在运行 `!!` 前，以及运行展开后属于危险操作的命令前，打印重写后的命令行（`↳ …`），方便确认将要执行的内容。运行 `help expansion` 查看完整说明。

同样的花括号写法也适用于 ntc 之外的一次性命令：`ntc mkf file{1..10}` 会创建十个文件。
bash 会在 ntc 启动前展开括号；cmd 原样传给 ntc，由 ntc 展开。
Windows PowerShell 会把未加引号的括号组当作 ScriptBlock 编码后传入，ntc 会将其还原，
因此同一条命令在 PowerShell 中也能使用。在 PowerShell 中，无法解析或会被截断的写法需要加引号：
`ntc mkd 'pdir/{a,b}'`，以及括号后还有内容的写法，例如 `ntc mkf 'file{1..10}.txt'`。

---

## 最新变化

- `clear` 现在支持 Windows 7/8/8.1：旧版控制台改用 Win32 控制台 API 清屏
  （用空格填充屏幕缓冲区并把光标移回原点，等同于 `cls`），不再发送旧版
  conhost 无法处理的 VT 转义序列。Windows 10/11 及其他平台仍沿用 ANSI 方式。
- `serve editor` 把编辑器 TUI 搬到浏览器：`ntceditor` 的 Web 界面，包含资源管理器
  侧栏、Monaco 标签页、运行内嵌 ntc shell 的 xterm.js 终端，以及
  Normal/Insert/Visual/Query/Command 模式，并使用当前 ntc 主题配色。
  默认绑定 `127.0.0.1:48765`；绑定到非回环地址时拒绝写入、终端和命令执行，
  并支持 `--auth user:pass`。在无法打开 TUI 编辑器的 Windows 7/8/8.1 上，
  `ne`/`nfe` 会提示改用 `serve editor` 或 `serve http-server`。
- `serve xo` 新增太空主题 XO 游戏服务：Simple XO（3×3，三子连线）、
  Complex XO（5×5，边缘落子会向外扩张，五子连线）和 SComplex XO
  （带 3–5 层色彩的行星和按种子生成的黑洞，二者都是障碍：不能落子，并会截断连线）。支持本地双人、
  机器人（Easy/Medium/Hard、Bot vs Bot）、2–4 人在线房间（O/X/W/Z，
  Simple 2P=3；Complex/SComplex 2P=5、3P=4、4P=3）、`xo.db` 设置，
  以及 `fill.wav` / `win.wav` / `lose.wav` 音效。
- `serve nsheet` 新增 Word/Excel 风格深色电子表格网页界面：可打开、新建并保存
  CSV/TSV/JSON/XLSX/XLS，采用 Excel 风格白色网格（第 1 行为表头，预显示 1..20 行和
  A..J 列，仅保留 Home/Help 标签），支持排序、搜索、增删行列、导出 CSV/JSON/Markdown；
  默认只读，`--allow-write` 才允许新建工作簿并原地保存全部五种格式（输出真正的
  XLSX/XLS）；终端版 `nsheet` 在 Windows 7/8/8.1 上拒绝打开并推荐 `serve nsheet`。
- `serve nsheet --allow-write` 新增 Excel 风格编辑：点击、Shift+点击或拖动选择区域，
  带清晰的选区边框和绿色填充柄；拖动填充数字、日期、文本+数字和字母序列
  （`a, b` → `c, d … x, y, z`）；向下/向右填充（`Ctrl+D`/`Ctrl+R`）；复制/剪切/粘贴
  并自动调整公式引用；撤销/重做；公式自动重算（`SUM`、`AVERAGE`、`COUNTIF`、
  `SUMIF`、`IF`、`IFERROR`、`ROUND`、文本和数学函数、`Σ Sum` 与
  `ƒx Function…`）；字号、粗体/斜体/下划线、文字/填充颜色、对齐、Format as Table、
  网格线开关和选区统计（Sum/Avg/Min/Max/Count）。XLSX 保存公式和单元格样式；
  CSV、TSV 和 JSON 保存公式，在 nsheet 中重新打开时会重算。
- `serve ndoc` 新增 Word 风格深色文档编辑器网页界面（默认端口 38536）：可打开、新建并保存 DOCX/DOC（旧版 Word 二进制/RTF）/HTML/Markdown/TXT，支持字体、字号、粗体/斜体/下划线/删除线、文字颜色与高亮、对齐、段落样式、项目符号/编号列表与缩进、表格（增删行列、切换表头）、嵌入 PNG/JPEG/GIF 图片（调整大小、替代文字、对齐）、撤销/重做、分页符和 A4/Letter 页面布局。默认只读，`--allow-write` 才允许新建和原地保存。DOCX 与 HTML 保留富文本格式，Markdown 与 TXT 会提示被丢弃的功能。旧版二进制 `.doc` 可按 Word 样式还原：样式继承（字体、小数号字号、RGB 颜色、标题级别）、段落间距与缩进、带样式的表格、按 PICF 尺寸显示的图片、目录/超链接/页码域、分节与页眉页脚、页码以及自动分页为独立纸张。
- 新的两行提示符：第一行 `ntc [dir ~ (git)] [YYYY-MM-DD HH:MM]`，第二行为可配置的
  光标符号（默认 `> `）；`config datetime ON|OFF` 开关时间戳（默认开），
  `config curzor_symbol <1-6>` 选择符号（`1=>` `2=$` `3=%` `4=#` `5=:!` `6=@`）。
  `mode highperformance` 在运行时隐藏 git 与 datetime，不修改 `config.toml`；
  `mode normal` 清除该覆盖。
- 配置管理：`config reset` / `config restore` 取代 `resetcg` / `restorecg`；
  `config backup [-f|--force]` 生成 `config.toml.bak`（或 `config_N.toml.bak`）；
  `config editor [key [value]|reset]` 查看/修改 `editor.toml`；`config open`、
  `config show` 分别等同 `opencg`、`showcg`；`help config` 已列出全部新命令并带
  `config` 前缀。
- 命令更新：`ne --init|--super file.ntc` 模板；`scr` 通过 bash/zsh 运行 `.sh`/`.zsh`，
  在 Windows 上通过 cmd/PowerShell 运行 `.cmd`/`.ps1`，其他非 `.ntc` 文件会被拒绝；
  `arc zip` / `arc unzip` 别名；`ignore show` / `care show`；`py_activate` 更名为
  `py_venv`、`py_deactivate` 更名为 `py_devenv`；`wi -c <cmd> [-d <秒>] [-l]`
  类似 `watch`（每 N 秒运行命令，默认 2 秒，`-l` 写入 `wi.log`，退出后保留终端滚动条），普通 `wi` 仍监视文件；
  启动提示改为三行并说明 `TAB` / `SHIFT+TAB` 幽灵提示切换。

---

## 截图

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

## 安装

### npm（所有平台）

```bash
npm install -g @nuengcoder/ntc
```

### pip（Windows x64 · Linux x64 · macOS x64 · macOS arm64）

```bash
pip install ntc-cli
```

注意：pip wheel 仅为上述四个平台发布。
Android/Termux arm64 和 Windows ARM64 未发布到 PyPI —— 请使用 npm 或
GitHub Release 二进制文件。

### 其他渠道

- GitHub Releases —— 适用于所有支持平台的预编译二进制文件：
  https://github.com/NuengCoder/ntc/releases
- Windows 安装程序 —— 见下表
- Discord —— 提问、反馈与发布消息：
  https://discord.gg/gpUxpVuyV

---

## 平台支持

| 平台 | npm | pip | GitHub Release | 备注 |
| ---- | :-: | :-: | :------------: | ---- |
| Windows 10/11 x64 | yes | yes | yes | `win_amd64` wheel |
| Windows 10/11 ARM64 | yes | no | yes | 尚未发布 pip wheel |
| Windows 7 x64 | yes | no | yes | 使用安装程序 / npm；签名需要 SHA-2 更新 KB4474419 + KB4490628 |
| Windows 7 ARM64 | yes | no | yes | 仅安装程序 / npm |
| Linux x64 (glibc) | yes | yes | yes | `manylinux_2_28` wheel |
| Linux ARM64 (glibc) | yes | no | yes | 尚未发布 pip wheel |
| macOS x64 | yes | yes | yes | `macosx_*_x86_64` |
| macOS ARM64 | yes | yes | yes | `macosx_*_arm64` |
| Android / Termux arm64 | yes | no | yes | 通过 npm 回退使用 Termux arm64 asset |

图例：yes = 支持 · no = 不可用

---

## 验证下载

GitHub Release 的每个文件都附带 `SHA256SUMS` 和由 `.github/workflows/sign-release.yml` 生成的 sigstore 无密钥签名（`.bundle`）。这可以证明文件来自本仓库的 GitHub Actions 工作流，但不能替代杀毒软件检查。请在所有手动构建的资产上传完成后，为该 tag 运行此工作流（发布 release 时它也会运行）。

```bash
# 1. 校验和
sha256sum -c SHA256SUMS        # macOS: shasum -a 256 -c SHA256SUMS

# 2. 验证来源
cosign verify-blob \
  --bundle ntc-v2.5.3-linux-x86_64.tar.gz.bundle \
  --certificate-identity-regexp 'https://github.com/NuengCoder/ntc/.*' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  ntc-v2.5.3-linux-x86_64.tar.gz
```

**macOS：** Mach-O 未签名，因为没有免费的 Apple Developer ID 或公证服务。通过 npm/curl 下载不会设置 quarantine 属性，大多数用户不会遇到 Gatekeeper。浏览器下载请使用 **系统设置 → 隐私与安全性 → 仍要打开**（macOS 15+ 已移除右键打开绕过方式）。

**Windows：** 除非 release notes 明确说明带有 SignPath Foundation 签名，否则可执行文件未签名。可用 `signtool verify /pa /v ntc.exe` 检查。Authenticode 会消除“未知发布者”提示，但不会阻止杀毒软件启发式检测；需要确认来源时请使用校验和与 cosign。

---

## 使用

```bash
ntc
```

---

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.lo.md">ລາວ</a> ·
  <b>中文</b>
</p>

<p align="center">
  <a href="https://github.com/NuengCoder/ntc">GitHub</a> ·
  <a href="https://github.com/NuengCoder/ntc/releases">Releases</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="https://discord.gg/gpUxpVuyV">Discord</a>
</p>
