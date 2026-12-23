@echo off
setlocal
set "ROOT=%~dp0.."
if not defined RAYLIB_VCVARS set "RAYLIB_VCVARS=C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
if not exist "%RAYLIB_VCVARS%" (
  echo Set RAYLIB_VCVARS to your Visual Studio vcvars64.bat path.
  exit /b 1
)
if not exist "%ROOT%\.tools\raylib\Scripts\ninja.exe" (
  echo Install the workspace-local CMake, libclang and Ninja tools first.
  exit /b 1
)
call "%RAYLIB_VCVARS%" >nul
if errorlevel 1 exit /b 1
set "PATH=%ROOT%\.tools\raylib\Lib\site-packages\cmake\data\bin;%ROOT%\.tools\raylib\Scripts;%PATH%"
set "LIBCLANG_PATH=%ROOT%\.tools\raylib\Lib\site-packages\clang\native"
set "CMAKE_GENERATOR=Ninja"
set "CMAKE_TOOLCHAIN_FILE=%ROOT%\scripts\raylib-msvc.cmake"
set "CARGO_TARGET_DIR=%ROOT%\target\raylib-msvc"
cargo %*
exit /b %errorlevel%
