@echo off
setlocal
pushd "%~dp0" || exit /b 1
echo Build and publish this Redboard version to GitHub?
type VERSION
echo This pushes the current branch to origin, creates a release and tag,
echo then commits and pushes the next patch version.
choice /C YN /M "Publish this version"
if not "%ERRORLEVEL%"=="1" exit /b 1
if exist ".tools\gh\bin\gh.exe" set "PATH=%CD%\.tools\gh\bin;%PATH%"
gh auth status --hostname github.com >nul 2>&1
if errorlevel 1 (
    echo Install GitHub CLI and sign in once with gh auth login before publishing.
    echo See the GitHub release instructions in README.md.
    pause
    exit /b 1
)
call "Build Release.cmd" --publish
set "result=%ERRORLEVEL%"
popd
exit /b %result%
