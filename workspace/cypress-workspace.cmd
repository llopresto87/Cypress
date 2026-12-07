@echo off
rem Drop-in launcher for Windows: runs the committed binary after a SHA-256 check.
setlocal
set "ACTUAL="
set "EXPECTED="
set "BIN=%~dp0bin\windows-x86_64"
if not exist "%BIN%\cypress-workspace.exe" goto missing
for /f "tokens=1" %%H in ('certutil -hashfile "%BIN%\cypress-workspace.exe" SHA256 ^| findstr /r /x "[0-9a-fA-F]*"') do set "ACTUAL=%%H"
if not exist "%BIN%\cypress-workspace.exe.sha256" goto mismatch
for /f "usebackq tokens=1" %%E in ("%BIN%\cypress-workspace.exe.sha256") do if not defined EXPECTED set "EXPECTED=%%E"
if not defined ACTUAL goto mismatch
if not defined EXPECTED goto mismatch
if /i not "%ACTUAL%"=="%EXPECTED%" goto mismatch
"%BIN%\cypress-workspace.exe" %*
exit /b %ERRORLEVEL%

:missing
echo No committed Windows binary in "%BIN%". See workspace\DEVELOPMENT.md. 1>&2
exit /b 1

:mismatch
echo Checksum missing or mismatched; refusing to run the binary. 1>&2
exit /b 1
