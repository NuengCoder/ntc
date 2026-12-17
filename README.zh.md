<p align="center">
  <img src="https://img.shields.io/badge/version-2.5.2-blue.svg" alt="Version 2.5.2"/>
</p>

<h1 align="center">ntc 2.5.2</h1>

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

将多种 CLI 工具集于一身，并配有便捷的导航命令。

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

- `open <路径>` 会在文件管理器中打开目录，把网页、图片、视频、文档、压缩包和程序
  交给系统默认程序；其他文件（文本、源码或未知扩展名）都用 ntc 自带的编辑器打开，
  `open -e`（`--edit`）可强制用编辑器打开任何文件。
  直接输入 `index.html`、`src/` 或 `"my notes.md"` 也可以。
  在 Windows 上，安装程序会把 ntc 加入资源管理器的**打开方式**列表。
- `ran` 目标支持 `os = ["windows"]` 和 `os = ["linux@arch"]`：一个 `NTCRANFILE`
  就能在任意平台驱动发布。不属于当前平台的目标会被拒绝，不适用的依赖会连同其子树跳过，
  `ran check` 会报告拼错的平台或发行版。
- `rmf *` 需要两次确认：先确认删除列出的匹配文件，再确认“真的确定吗”。
  指定单个文件仍然不询问直接删除。
- `rnmf` 和 `rnmd` 支持带空格的文件名：两个操作数都可以使用多个 `*` 和
  `{mp3,mp4}` 扩展名集合，`rnmf -s " " -rp "_" -e "{mp3,mp4}"` 可原地改写文件名。
- `ndb er` 会在数据库旁生成自包含的 `<db>.er.html` ER 图（卡片可拖动、外键高亮），
  `serve ndb` 则直接在浏览器中展示同一张图，无需写出文件。
- 每个 `serve` 服务都有**自己的默认端口**并绑定 `127.0.0.1`
  （files 5555、http-server 5080、git 7124、igcare 9730 …）；
  只有传入 `--bind` 才会暴露到局域网。
- `serve files` 为每次传输和文件操作打印含客户端 IP 的日志；
  `--quiet` / `--no-log` 可将其关闭。
- `serve <service> help` 显示该服务的全部旗标和示例，hinter 也会在每个服务名后补全 `help`。
- `ntpkg` 以 `docker` 安装 **Docker Desktop**（原独立 CLI 包改名为 `docker-cli`），
  并新增 `postman`。
- `git` 的 hinter 会补全 `branch`、`switch`、`log`、`reset` 和 `remote` 的旗标，
  `git log <flags>` 现在会调用真正的 git。
- `serve` 新增了多个服务：`mycom`（机器仪表盘）、`network`（Postman 风格实验台）、
  `tutorial --full`（页面里的真实终端）、`deadlock`（浏览器密码库）、
  `igcare`（忽略/关照列表编辑器）和 `calmath`（计算与格式转换）。
- `ran add <target> -c "cmd"` 创建任务，只更新传入的标志（`-d`、`-os`、`-g`、`-b`）；
  `ran edit <target>` 对已有任务做同样的事。TOML ranfile 中的注释会保留。
- `todo append <n> "text"` 在任务 N 末尾追加文本；末尾的 `!` 或 `!!`
  会设置任务优先级。
- `enhash` 新增 `crc`（CRC-32，8 位十六进制）和 `ck`（POSIX `cksum`），
  `fake` 新增 `hash_ck` 类型。
- 在 ntc shell 之外，`ntc tp` 只输出所选路径，`ntc gos` / `ntc gosc` 则在
  菜单之后输出所选路径且不显示目录树；因此 `cd "$(ntc tp work)"` 可用。
  剪贴板不可用时，`ntc pathcp` 会输出路径。
- 配置保存更安全：写入失败不会截断 `config.toml`，损坏的文件会保留为
  `config.toml.corrupt-<stamp>`，损坏的 `ntconfig.toml` 不会被替换。
- `help --category`（`help -c`）按类别分组显示命令——网络、导航、文件、
  运行/别名、路径/配置、搜索、文本等；单独的 `help` 仍是紧凑列表，
  `help --all` 仍是完整参考。类别标题已翻译为四种语言。
- `txtf`、`txtc`、`view` 和 `viewf` 接受 `--betw A[:B]`，支持与 `betw`
  相同的写法（单行、`f/s/h`、`l/g/e`、`m`、`fm/mf`、`ml/lm`、`10p` …），
  `txtc` 还接受 `--head` 和 `--tail`。
- `ui normal|modern` 切换界面字符：`ui normal`（默认）使用简易 ASCII
  （`|--`、`+`、`=`、`|`、spinner `|/-\`），`ui modern` 使用完整的制表符字符。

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
  <img src="assets/serve_git.png" alt="serve git" width="32%">
  <img src="assets/serve_arc.png" alt="serve arc" width="32%">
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
  --bundle ntc-v2.5.2-linux-x86_64.tar.gz.bundle \
  --certificate-identity-regexp 'https://github.com/NuengCoder/ntc/.*' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  ntc-v2.5.2-linux-x86_64.tar.gz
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
