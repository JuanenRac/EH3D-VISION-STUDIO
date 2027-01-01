@echo off
rem Runs eh3d-vision with its sample. Extra arguments replace the sample: run.bat [ARGUMENTS]
cd /d "%~dp0"
set "ARGS=align examples/design.csv examples/measured.csv"
rem the arguments are handed over as they were written: comparing them would break on a quoted path with a space
if not "%~1"=="" goto :given
cargo run --release --quiet -- %ARGS%
goto :done
:given
cargo run --release --quiet -- %*
:done
set "RC=%ERRORLEVEL%"
if not defined NOPAUSE pause
exit /b %RC%
