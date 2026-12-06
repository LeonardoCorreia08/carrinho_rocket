@echo off
title Carrinho de Compras - Desafio da DIO
color 0B

echo ========================================================
echo   INICIANDO PROJETO: CARRINHO DE COMPRAS (RUST + ANGULAR)
echo   by: Leonardo Correia
echo ========================================================
echo.

:: Verifica se as pastas existem
if not exist "%~dp0backend-rocket" (
    echo [ERRO] Pasta "backend-rocket" nao encontrada!
    pause
    exit /b 1
)

if not exist "%~dp0frontend-angular" (
    echo [ERRO] Pasta "frontend-angular" nao encontrada!
    pause
    exit /b 1
)

:: 1. Inicia o Backend Rocket em uma nova janela
echo [1/2] Iniciando Backend Rust (Rocket + SQLite)...
start "Backend - Rocket API (Porta 8000)" cmd /k "cd /d "%~dp0backend-rocket" && cargo run"

:: Aguarda 3 segundos antes de subir o frontend
timeout /t 3 /nobreak >nul

:: 2. Inicia o Frontend Angular em uma nova janela
echo [2/2] Iniciando Frontend Angular (Porta 4200)...
start "Frontend - Angular App (Porta 4200)" cmd /k "cd /d "%~dp0frontend-angular" && npm start"

:: Aguarda 5 segundos e abre o navegador automaticamente
timeout /t 5 /nobreak >nul
start http://localhost:4200

echo.
echo Servidores iniciados com sucesso!
echo - Backend API: http://127.0.0.1:8000/api
echo - Frontend:    http://localhost:4200
echo.
pause