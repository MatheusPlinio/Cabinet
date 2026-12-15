# Launcher

Biblioteca pessoal no Windows para jogos e emuladores que você já instalou. O app não baixa nada: você cadastra o executável, ou o emulador e a ROM, e aperta Jogar.

O núcleo é Rust (Tauri 2). A interface é web. Os dados ficam num SQLite na pasta do app. Não usa Docker: o launcher precisa abrir programas na sua sessão do Windows.

## Ambiente

- [rustup](https://rustup.rs/) com a toolchain stable (MSVC)
- Build Tools do Visual Studio com o compilador C++ (MSVC)
- [Node.js LTS](https://nodejs.org/)
- WebView2, já presente no Windows 10 e 11

Esta pasta está no OneDrive. Deixe `node_modules/` e `src-tauri/target/` fora da sincronização. O OneDrive trava arquivo do compilador Rust.

## Comandos

```bash
npm install
npm run tauri dev
npm run tauri build
```

`npm run tauri dev` abre a janela. `npm run tauri build` gera o executável.
