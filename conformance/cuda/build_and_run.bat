@echo off
REM SPDX-License-Identifier: MIT OR Apache-2.0
REM KISS-Conform 6.6 on-device slice -- Windows build+run driver.
REM (ASCII only: cmd mis-parses non-ASCII bytes in REM lines under the OEM codepage.)
REM
REM Compiles fmax_ieee.cu with nvcc and runs it on the local GPU, propagating the
REM program's exit code (0 = PASS, 1 = divergence/FAIL, 2 = CUDA env error) so the
REM Rust integration test (tests/device.rs) can assert on it.
REM
REM Any arguments are passed straight through to nvcc, so the negative control is
REM   build_and_run.bat -DUSE_FMAXF_INTRINSIC
REM
REM Env knobs (all optional):
REM   KISS_CUDA_ARCH    GPU arch          (default sm_89, the RTX 4070 / Ada)
REM   KISS_VCVARS_VER   MSVC toolset pin  (default: none, vcvarsall's own default, the newest installed)
REM
REM Why the MSVC pin is optional: the pin was 14.29 (VS 2019) because CUDA 13.3's headers once
REM rejected the VS 2026-era STL with std::aligned_storage / result_of static_assert failures, but
REM 14.29 is not installed on the dev box any more (VS 18 Community carries 14.52 and 14.53), so a
REM hard default made every run fail with "vcvarsall failed for toolset 14.29". The default is now
REM no pin; set KISS_VCVARS_VER=<toolset> to select one (vcvarsall -vcvars_ver).
setlocal EnableDelayedExpansion

if "%KISS_CUDA_ARCH%"=="" set KISS_CUDA_ARCH=sm_89
REM KISS_CUDA_SRC selects the .cu to build (default the hand-written fmax slice).
if "%KISS_CUDA_SRC%"=="" set KISS_CUDA_SRC=fmax_ieee.cu

set SCRIPT_DIR=%~dp0

REM Locate vcvarsall.bat via vswhere (ships with every VS 2017+ installer).
set VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe
if not exist "%VSWHERE%" set VSWHERE=%ProgramFiles%\Microsoft Visual Studio\Installer\vswhere.exe
REM `-all`, not `-latest`, and no -requires filter: on this box's VS 18 Community, `vswhere -latest` (with or
REM without -requires VC.Tools.x86.x64) prints nothing although the install and its toolsets exist, while
REM `-all` finds it; the vcvarsall existence check below is the real test. The last instance listed wins.
for /f "usebackq tokens=*" %%i in (`"%VSWHERE%" -all -products * -property installationPath`) do set VSINSTALL=%%i
if "%VSINSTALL%"=="" (
  echo ERROR: no Visual Studio C++ toolset found via vswhere
  exit /b 2
)
set VCVARS=%VSINSTALL%\VC\Auxiliary\Build\vcvarsall.bat

if not exist "%VCVARS%" (
  echo ERROR: vcvarsall.bat not found under %VSINSTALL%
  exit /b 2
)
set VCVARS_ARGS=x64
if not "%KISS_VCVARS_VER%"=="" set VCVARS_ARGS=x64 -vcvars_ver=%KISS_VCVARS_VER%
call "%VCVARS%" %VCVARS_ARGS% >nul 2>&1
if errorlevel 1 (
  echo ERROR: vcvarsall failed for toolset %KISS_VCVARS_VER%
  exit /b 2
)

REM CireSnave 2026-12-17, board 682 D: every nvcc compile needs this define, else cudafe++ dies
REM (0xC0000005) on MSVC 14.52/14.53. Appended, so any caller-set flags are kept.
set NVCC_APPEND_FLAGS=%NVCC_APPEND_FLAGS% -D_ALLOW_COMPILER_AND_STL_VERSION_MISMATCH
cd /d "%SCRIPT_DIR%"
set OUT=%TEMP%\kiss_ondevice_%RANDOM%.exe
nvcc -O2 -arch=%KISS_CUDA_ARCH% %* %KISS_CUDA_SRC% -o "%OUT%"
if errorlevel 1 (
  echo ERROR: nvcc compile failed
  exit /b 2
)
"%OUT%"
set RC=%errorlevel%
del "%OUT%" >nul 2>&1
exit /b %RC%
