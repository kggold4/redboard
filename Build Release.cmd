@echo off
setlocal
pushd "%~dp0" || exit /b 1

rem Prefer a project-local installation when available, otherwise use PATH.
if exist ".tools\cargo\bin\cargo.exe" (
    set "CARGO_HOME=%CD%\.tools\cargo"
    set "RUSTUP_HOME=%CD%\.tools\rustup"
    set "PATH=%CD%\.tools\cargo\bin;%CD%\.tools\mingw64\bin;%PATH%"
)
if exist ".tools\zig\ziglang\zig.exe" (
    set "PATH=%CD%\.tools\zig\ziglang;%PATH%"
    set "CARGO_ZIGBUILD_CACHE_DIR=%CD%\target"
    set "ZIG_GLOBAL_CACHE_DIR=%CD%\.tools\zig-cache"
    set "ZIG_LOCAL_CACHE_DIR=%CD%\.tools\zig-local"
)

if exist ".tools\gh\bin\gh.exe" set "PATH=%CD%\.tools\gh\bin;%PATH%"
if /i "%~1"=="--publish" (
    cargo release --publish
) else (
    cargo release
)
set "result=%ERRORLEVEL%"
if not "%result%"=="0" echo Release failed. See the errors above and the setup instructions in README.md.
popd
if /i not "%~1"=="--no-pause" pause
exit /b %result%
