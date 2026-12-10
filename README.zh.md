<p align="center">
  <img src="https://img.shields.io/badge/version-2.5.1-blue.svg" alt="Version 2.5.1"/>
</p>

<h1 align="center">ntc 2.5.1</h1>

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

---

## 最新变化

- `serve` 的每个服务现在都有**独立的默认端口**并绑定 `127.0.0.1`
  （http-server 5080、files 5555、fake 6115、git 7124、igcare 9730 …）；
  只有传入 `--bind` 才会暴露到局域网。
- `serve files` 为每次上传、下载、新建文件夹、重命名和删除打印含客户端 IP 的日志；
  `--quiet` / `--no-log` 可将其关闭。
- `serve mycom --all`（以及 `sys --all` / `top --all`）会在页面、文本报告和 JSON 中
  加入 GPU 列表和当前 Wi-Fi 网络。
- `txtf` 在以非 root/管理员身份运行时，将 `.env` 的值显示为 `NAME=******`。
- `config env NAME=value` 现在与 `config env NAME value` 等效。
- `ntpkg` 现在以 `docker` 安装 **Docker Desktop**；原有独立 CLI 包改名为
  `docker-cli`，并新增 `postman` 包。
- `serve <service> help` 显示该服务的全部旗标与示例（hinter 也会在每个服务名后
  补全 `help`）。
- `git` 的 hinter 会补全 `branch`、`switch`、`log`、`reset` 和 `remote` 的旗标，
  `git log <flags>` 现在会调用真正的 git。
- `serve mycom` 是带左侧导航的机器仪表盘（**Sys**、**Pid**、**This machine**、
  **User path**、**System path**、**Startup**、**Env**）；`--allow-edit` 解锁启动项编辑，
  修改 PATH 还需要管理员或 root 权限。
- `serve calmath` 在浏览器中运行 shell 的数学引擎，并可对数据进行编码、解码或格式转换。
- `serve igcare` 可在浏览器中编辑两份存储的忽略/关照列表，并导入导出 `.ntc.igcare`；
  `--allow-edit`（仅回环）允许增删条目。
- `serve deadlock` 在浏览器中解锁加密密码库：主密码只留在标签页内并随每次请求发送，
  监听地址仅限回环。
- `serve tutorial` 在浏览器中阅读引导课程：每一步的目标、要输入的命令、提示和另一条可试命令，
  并准备好终端 `tutorial` 使用的沙盒；进度只保存在当前标签页。
- `serve tutorial --full` 在页面里打开一个真实终端（仅回环）：服务端为每个会话保留一个 `ntc`
  子进程，`cd`、别名和变量在步骤之间延续，步骤是否完成由教程本身判定。提示、跳过和重启仍在，
  终端教程的允许清单同样生效。
- `serve network` 是 Postman 风格的实验台：请求构建器（方法、URL、参数、标头、认证、请求体、超时）
  带响应查看器和 cURL 复制，还有类型化 DNS 查询、端口扫描、网页路径扫描、ping 与 trace、
  下载到文件与从文件上传、SMTP 测试，以及本机已安装的 nmap / tshark / hashcat / sqlmap。
  凡是要运行本地程序或读写文件的功能都需要回环绑定。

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
  --bundle ntc-v2.5.1-linux-x86_64.tar.gz.bundle \
  --certificate-identity-regexp 'https://github.com/NuengCoder/ntc/.*' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  ntc-v2.5.1-linux-x86_64.tar.gz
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
  <a href="CHANGELOG.md">Changelog</a>
</p>
