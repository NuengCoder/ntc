@echo off
rem build_ohos.cmd - cross-compile ntc for OpenHarmony (OHOS).
rem Usage: packaging\build_ohos.cmd [arm64|x86_64]   (default: arm64)
rem
rem Uses the HarmonyOS Command Line Tools native SDK (clang + sysroot).
rem Set OHOS_SDK to the ...\openharmony\native directory to override the
rem detected install. This script sets its environment locally (setlocal), so
rem it never changes PATH or env for win32/win7amd/win7arm builds.
rem Output:
rem   arm64  -> target\aarch64-unknown-linux-ohos\release\ntc
rem   x86_64 -> target\x86_64-unknown-linux-ohos\release\ntc

setlocal

set "ARCH=%~1"
if not defined ARCH set "ARCH=arm64"

if /i "%ARCH%"=="arm64" (
  set "TRIPLE=aarch64-unknown-linux-ohos"
  set "TENV=aarch64_unknown_linux_ohos"
  set "TUPPER=AARCH64_UNKNOWN_LINUX_OHOS"
) else if /i "%ARCH%"=="x86_64" (
  set "TRIPLE=x86_64-unknown-linux-ohos"
  set "TENV=x86_64_unknown_linux_ohos"
  set "TUPPER=X86_64_UNKNOWN_LINUX_OHOS"
) else (
  echo ERROR: unknown OHOS arch "%ARCH%" - use arm64 or x86_64.
  exit /b 1
)

if not defined OHOS_SDK (
  if exist "D:\HarmonyOS\cli\command-line-tools\sdk\default\openharmony\native\llvm\bin\clang.exe" set "OHOS_SDK=D:\HarmonyOS\cli\command-line-tools\sdk\default\openharmony\native"
)
if not defined OHOS_SDK (
  if exist "D:\HarmonyOS\DevEco Studio\sdk\default\openharmony\native\llvm\bin\clang.exe" set "OHOS_SDK=D:\HarmonyOS\DevEco Studio\sdk\default\openharmony\native"
)
if not defined OHOS_SDK (
  echo ERROR: OHOS native SDK not found. Install HarmonyOS Command Line Tools
  echo or set OHOS_SDK to the ...\openharmony\native directory.
  exit /b 1
)

set "OHOS_SDK_F=%OHOS_SDK:\=/%"
if not exist "%OHOS_SDK%\llvm\bin\clang.exe" (
  echo ERROR: clang not found at "%OHOS_SDK%\llvm\bin\clang.exe".
  exit /b 1
)

rem The default SDK is already configured in .cargo/config.toml. Setting the
rem same values through env would change Cargo's fingerprint and force a full
rem rebuild, so only export the overrides for a non-default OHOS_SDK.
set "DEFAULT_SDK=D:/HarmonyOS/cli/command-line-tools/sdk/default/openharmony/native"
if /i not "%OHOS_SDK_F%"=="%DEFAULT_SDK%" (
  set "OHOS_CLANG=%OHOS_SDK_F%/llvm/bin/clang.exe"
  set "OHOS_SYSROOT=%OHOS_SDK_F%/sysroot"
  set "CC_%TENV%=%OHOS_CLANG%"
  set "AR_%TENV%=%OHOS_SDK_F%/llvm/bin/llvm-ar.exe"
  set "CFLAGS_%TENV%=--target=%TRIPLE% --sysroot=%OHOS_SYSROOT% -D__MUSL__"
  set "CARGO_TARGET_%TUPPER%_LINKER=%OHOS_CLANG%"
  set "CARGO_TARGET_%TUPPER%_AR=%OHOS_SDK_F%/llvm/bin/llvm-ar.exe"
  set "CARGO_TARGET_%TUPPER%_RUSTFLAGS=-Clink-arg=--target=%TRIPLE% -Clink-arg=--sysroot=%OHOS_SYSROOT% -Clink-arg=-D__MUSL__"
)

cargo build --release --target %TRIPLE%
if %errorlevel% neq 0 exit /b %errorlevel%
echo Build complete: target\%TRIPLE%\release\ntc
