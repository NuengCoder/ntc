@echo off
rem Cross-compile for Windows ARM64 (MSVC).
rem Uses vswhere/VSINSTALLDIR to locate Visual Studio portably;
rem falls back to the previous hardcoded path. Toolchain: vcvars
rem x64_arm64 pinned to the newest MSVC toolset that really ships the
rem ARM64 set (headers + HostX64\arm64 cl.exe + lib\arm64 msvcrt.lib)
rem plus rust-lld (see .cargo\config.toml).
rem Output: target\aarch64-pc-windows-msvc\release\ntc.exe
rem Also needs clang.exe on PATH: ring forces clang for every aarch64 +
rem windows target (see packaging\find_clang.cmd).

set "VSROOT="
if exist "%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" (
  for /f "usebackq tokens=*" %%i in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools -property installationPath 2^>nul`) do set "VSROOT=%%i"
)
if not defined VSROOT if defined VSINSTALLDIR set "VSROOT=%VSINSTALLDIR%"
if not defined VSROOT set "VSROOT=D:\VS"
if not exist "%VSROOT%\VC\Auxiliary\Build\vcvarsall.bat" (
  echo ERROR: vcvarsall.bat not found under "%VSROOT%".
  echo Set VSINSTALLDIR to your Visual Studio install, or install the
  echo "Desktop development with C++" workload with ARM64 build tools.
  exit /b 1
)

rem Pick the newest MSVC toolset that has the whole ARM64 set: cl.exe under
rem HostX64\arm64, lib\arm64\msvcrt.lib AND the C/C++ headers. Installs
rem differ - 14.44 here ships no include dir at all and 14.51 has no ARM64
rem cl.exe - so a hardcoded -vcvars_ver leaves INCLUDE without vcruntime.h
rem and ring's clang aborts with "'vcruntime.h' file not found".
set "MSVCVER="
for /d %%d in ("%VSROOT%\VC\Tools\MSVC\*") do (
  if exist "%%d\include\vcruntime.h" if exist "%%d\bin\HostX64\arm64\cl.exe" if exist "%%d\lib\arm64\msvcrt.lib" set "MSVCVER=%%~nxd"
)
if not defined MSVCVER (
  echo ERROR: no MSVC toolset with the complete ARM64 set under
  echo "%VSROOT%\VC\Tools\MSVC" - install the ARM64 build tools plus the
  echo C++ headers for that toolset.
  exit /b 1
)
echo Using MSVC toolset %MSVCVER%

call "%VSROOT%\VC\Auxiliary\Build\vcvarsall.bat" x64_arm64 -vcvars_ver=%MSVCVER%
if %errorlevel% neq 0 exit /b %errorlevel%

rem ring (russh / ureq / lettre) overrides its compiler to clang for every
rem aarch64 + windows target, and vcvars does not put LLVM on PATH - without
rem this the build dies with "failed to find tool \"clang\"".
call "%~dp0find_clang.cmd"
if errorlevel 1 exit /b 1

rem Compose LIB for the two links sharing this shell: repo-local libs,
rem x64 CRT, SDK x64, then the vcvars ARM64 dirs.
rem Without this, host x64 links pick up the ARM64 msvcrt.lib and fail
rem with LNK4272 + unresolved externals (memcpy, __CxxFrameHandler3,
rem mainCRTStartup, ...). A pinned toolset can ship no x64 libs,
rem so find any installed toolset that has them (newest wins).
rem NOTE: rust-lld does read LIB (an earlier comment here claimed it does
rem not) - it just searches it *after* every /LIBPATH dir. Because LIB has
rem to stay x64-first for the host links, the ARM64 dirs are handed to
rem every target link as /LIBPATH further down (see ARM64RSP).
set "ARM64LIB=%LIB%"
set "X64MSVCLIB="
for /d %%d in ("%VSROOT%\VC\Tools\MSVC\*") do if exist "%%d\lib\x64\msvcrt.lib" set "X64MSVCLIB=%%d\lib\x64"
if not defined X64MSVCLIB echo WARNING: no MSVC x64 libs found; host links will fail.
set "LIB=%~dp0arm64-libs"
if defined X64MSVCLIB set "LIB=%LIB%;%X64MSVCLIB%"
if defined WindowsSdkDir if defined WindowsSDKVersion set "LIB=%LIB%;%WindowsSdkDir%lib\%WindowsSDKVersion%ucrt\x64;%WindowsSdkDir%lib\%WindowsSDKVersion%um\x64"
set "LIB=%LIB%;%ARM64LIB%"

rem Give *every* aarch64 link the ARM64 lib dirs as /LIBPATH, which lld-link
rem searches before LIB. build.rs already emits them for ntc itself, but a
rem dependency that declares a cdylib (cargo links it even though ntc only
rem uses the rlib) has no build script of its own, so it fell back to LIB
rem and resolved kernel32.lib / ntdll.lib / ws2_32.lib to the x64 SDK
rem copies: "machine type x64 conflicts with arm64". sevenz-rust is such a
rem crate.
rem A response file is required because cargo splits RUSTFLAGS on
rem whitespace and the SDK path contains spaces (quotes are not honoured).
if not defined WindowsSdkDir (
  echo ERROR: vcvars did not set WindowsSdkDir - the Windows SDK was not found.
  echo Install the Windows SDK, or run this from a normal shell rather than a
  echo sandbox that blocks reg.exe ^(vcvarsall.bat locates the SDK with it^).
  exit /b 1
)
set "ARM64RSP=%TEMP%\ntc-arm64-link.rsp"
if not "%ARM64RSP: =%"=="%ARM64RSP%" (
  echo ERROR: TEMP contains a space: %TEMP%
  echo Point TEMP at a space-free directory and retry.
  exit /b 1
)
> "%ARM64RSP%" echo /LIBPATH:"%VCToolsInstallDir%lib\ARM64"
>> "%ARM64RSP%" echo /LIBPATH:"%WindowsSdkDir%lib\%WindowsSDKVersion%ucrt\arm64"
>> "%ARM64RSP%" echo /LIBPATH:"%WindowsSdkDir%lib\%WindowsSDKVersion%um\arm64"
rem Target-specific RUSTFLAGS *replace* .cargo\config.toml's target flags
rem instead of merging, so the lld flavor has to be repeated here.
set "CARGO_TARGET_AARCH64_PC_WINDOWS_MSVC_RUSTFLAGS=-Clinker-flavor=lld-link -Clink-arg=@%ARM64RSP%"

rem Use clang-cl, not the toolset's cl.exe: cc would otherwise pick the
rem newest toolset (no ARM64 compiler there) and emit x64 objects, while cl.exe
rem itself ignores the .S sources aws-lc-sys needs for ARM64 (missing objects
rem make llvm-ar fail). clang-cl handles both C and ARM64 assembly, and takes
rem the headers/libs from the vcvars toolset pinned above.
set "CC_aarch64_pc_windows_msvc=%CLANG_DIR%clang-cl.exe"
if not exist "%CC_aarch64_pc_windows_msvc%" (
  echo ERROR: clang-cl.exe not found next to clang.exe ^(%CLANG_DIR%^).
  exit /b 1
)

cargo build --release --target aarch64-pc-windows-msvc
if %errorlevel% neq 0 exit /b %errorlevel%
echo Build complete: target\aarch64-pc-windows-msvc\release\ntc.exe
