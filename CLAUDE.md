# CLAUDE.md

Instruções para o Claude Code neste projeto. Leia também `ARQUITETURA.md`.

## Projeto

Cliente SSH/Telnet/Raw/serial em Rust com egui. Este repositório é a **versão para Windows** 10 e 11 (64 bits). As versões para Ubuntu e Android ficam em repositórios próprios (`KiTTY-Rust-Ubuntu` e `KiTTY-Rust-Android`): não implemente recursos de Linux aqui.

O dono do projeto é o Israel. Responda, comente o código e escreva os textos em português do Brasil.

## Comandos

No Windows:

```bat
compilar.bat                   :: compila e copia kitty.exe para esta pasta
cargo test                     :: 19 testes
cargo build --release          :: binário em target\release\kitty.exe
```

- Rust 1.95 ou mais novo, com as ferramentas de C++ da Microsoft.
- `KITTY_DATA` troca a pasta de dados. Sempre use nos testes, para não tocar nos dados reais. No PowerShell: `$env:KITTY_DATA = "$env:TEMP\kitty-teste"`.
- `KiTTY-Rust.exe` é o executável pronto, versionado no Git. O `compilar.bat` gera `kitty.exe` e não o atualiza.

Em um computador com Linux, para desenvolver:

- `cargo check` e `cargo test` funcionam, mas não compilam o código `cfg(windows)`. Passar neles não prova que o Windows compila.
- Pacotes: `build-essential pkg-config libfontconfig-dev`.
- Para compilar o `.exe`: `rustup target add x86_64-pc-windows-gnu`, pacote `mingw-w64` e `cargo build --release --target x86_64-pc-windows-gnu`. O arquivo sai em `target/x86_64-pc-windows-gnu/release/kitty.exe`. Para publicar, use também `RUSTFLAGS="--remap-path-prefix=$HOME=/build"`; sem isso, o `.exe` leva os caminhos da sua pasta pessoal.
- O programa abre no Wine. Para testar a atualização, ponha um `curl.exe` falso no `system32` do Wine, que devolva um JSON de Release e copie um `.exe`.
- Senhas, bandeja, transparência, som e janelas de arquivo não funcionam fora do Windows. `KITTY_PICK=/caminho` simula a escolha de arquivo.

## Regras do código

- **Todo texto visível usa os dois idiomas:** `t("Português", "English")` ou `tf("… {}", "… {}", valor)`. Nunca escreva texto solto na interface.
- **Cores e fontes vêm de `theme::c()`.** Confira toda tela nova no escuro e no claro. O âmbar é só para a ação principal e o foco.
- Reaproveite `ui/widgets.rs` (`primary`, `button`, `field`, `row`, `toggle`, `dialog`).
- **Nunca bloqueie a linha da interface.** Rede e disco lento vão para o Tokio ou outra linha; volte por `FromConn` e `request_repaint`.
- Segure o `Mutex` do `Emulator` pelo menor tempo possível, e nunca atravesse um `.await` com ele.
- Código que só existe no Windows fica em `win.rs`, `secret.rs`, `import.rs`, `update.rs` e `try_agent` (`conn/ssh.rs`), sempre com uma versão mínima em `cfg(not(windows))`. Ela serve só para compilar e rodar os testes em um computador com Linux.
- Campo novo em `Session` ou `Settings` precisa de valor padrão, para abrir os arquivos já salvos.
- Mudou algo que o usuário percebe? Atualize o `CHANGELOG.md`.

## Armadilhas já encontradas

- `egui-winit` precisa da opção `clipboard`. Sem ela tudo compila, mas Ctrl+V não vê a área de transferência do sistema.
- O egui entrega Ctrl+C e Ctrl+V como `Event::Copy` e `Event::Paste`, mas Ctrl+Shift+C e Ctrl+Shift+V como teclas comuns. `ui/terminal.rs` trata os dois casos.
- `consume_shortcut` aceita Shift a mais: Ctrl+Shift+F3 contaria como Ctrl+F3. Use a função `hit` de `shortcuts()`, que exige a combinação exata.
- Em um campo de texto, leia `lost_focus()` antes de chamar `request_focus()`; na ordem inversa, o Enter para de funcionar.
- Os teclados brasileiros usam AltGr para `/`, `?` e outros. `encode_text` só trata Alt como Meta em letras, números, `.` e `_`.
- Máquina virtual sem aceleração e Área de Trabalho Remota só têm OpenGL 1.1. No Wine, `MESA_GL_VERSION_OVERRIDE=1.1` simula isso, mas o DirectX 12 do Wine também falha: confirme a troca em um Windows de verdade.
- Se a conexão cair dentro do htop ou do vim, `Emulator::notice` restaura a tela normal.

## Segurança: não afrouxe

- Não grave senha sem cifra, nem como solução provisória. Sem cofre, não grave.
- Não escreva senhas em registros, mensagens ou testes.
- Não aceite automaticamente a identidade do servidor, principalmente quando ela mudou.
- Não ligue algoritmos antigos por padrão.
- Não troque o programa sem conferir o SHA-256 do arquivo baixado.
- Mantenha `safe_name`, `encode_paste` e a restrição a `http`/`https` nos links.

## Como lançar uma versão

1. Suba `version` em `Cargo.toml` e `Cargo.lock` e feche a seção no `CHANGELOG.md`.
2. Rode os testes, compile e copie o resultado para `KiTTY-Rust.exe`.
3. Envie o commit e publique uma Release com a tag `vX.Y.Z` e o `KiTTY-Rust.exe`, sem mudar o nome. O GitHub junta o código-fonte sozinho.

Sem a Release, ninguém é avisado. Rascunho e pré-lançamento não contam.

## Como testar

Rode `cargo test` e depois teste de verdade no Windows, com um servidor SSH de teste e `KITTY_DATA` temporário. Para mudanças visuais, tire capturas da tela nos dois temas.

Roteiro mínimo antes de entregar:

- conectar com senha errada e depois com a certa
- salvar favorito, fechar o programa, abrir e conectar por ele
- copiar e colar pelo teclado; colar várias linhas
- abrir o htop, redimensionar a janela e sair
- derrubar o servidor e ver a reconexão
- enviar e baixar um arquivo com acento no nome
- trocar idioma e tema
- enviar para a bandeja e voltar

Ainda sem teste: porta serial física, proxy com usuário e senha corretos, Pageant e `compilar.bat`.
