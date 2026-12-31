@echo off
title Compiling ROG_ProcessFreezer-v3.exe ...
echo Compiling ROG_ProcessFreezer-v3.exe ...
"%SystemRoot%\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /codepage:65001 /target:winexe /optimize+ /win32icon:"%~dp0ROG_ProcessFreezer-v3.ico" /out:"%~dp0ROG_ProcessFreezer-v3.exe" "%~dp0ROG_ProcessFreezer-v3.cs"
if %errorlevel% neq 0 (
    echo.
    echo [FAILED] Make sure ROG_ProcessFreezer-v3.cs and ROG_ProcessFreezer-v3.ico are in the same folder and close any running ROG_ProcessFreezer-v3.exe first.
    pause
    exit /b 1
)
echo [SUCCESS] Generated ROG_ProcessFreezer-v3.exe!
start "" "%~dp0ROG_ProcessFreezer-v3.exe"