@echo off
rem Drop-in launcher for Windows: runs the committed binary after a SHA-256 check.
setlocal
set "BIN=%~dp0bin\windows-x86_64"
if not exist "%BIN%\cypress-workspace.exe" (
  echo No committed Windows binary in %BIN%. See workspace\DEVELOPMENT.md. 1>&2
  exit /b 1
)
for /f "tokens=1" %%H in ('certutil -hashfile "%BIN%\cypress-workspace.exe" SHA256 ^| findstr /r "^[0-9a-f]*$"') do set "ACTUAL=%%H"
set /p EXPECTED=<"%BIN%\cypress-workspace.exe.sha256"
for /f "tokens=1" %%E in ("%EXPECTED%") do set "EXPECTED=%%E"
if /i not "%ACTUAL%"=="%EXPECTED%" (
  echo Checksum mismatch; refusing to run the binary. 1>&2
  exit /b 1
)
"%BIN%\cypress-workspace.exe" %*
