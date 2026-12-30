# Histórico de mudanças

O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e as versões seguem o [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

## [1.1.1] - 2026-12-29

### Corrigido
- O programa não abria, sem avisar, onde não há OpenGL 2, como em máquinas virtuais e na Área de Trabalho Remota. Agora ele usa o DirectX 12 nesses casos
- Se a janela não puder ser aberta, uma mensagem mostra o motivo

## [1.1.0] - 2026-12-29

### Adicionado
- Atualização pelo próprio programa: **Atualizar** baixa o `KiTTY-Rust.exe` da última Release, confere o SHA-256 informado pelo GitHub, troca o programa e o reabre. Com conexões abertas, ele não reabre sozinho: mostra **Reabrir agora**
- Página Atualização em Configurações, com **Verificar atualizações**, que mostra a versão instalada e a do GitHub
- Verificação ao abrir, com uma faixa na página inicial quando há versão nova, ou um aviso rápido se o programa abrir direto em uma sessão
- Executável publicado em Releases

### Alterado
- Documentação só para Windows. As versões para Ubuntu e Android têm repositório próprio
- `LICENSE` no formato padrão da licença MIT, com o autor deste programa e o crédito ao KiTTY

## [1.0.0] - 2026-12-23

Primeira versão, reescrita em Rust a partir das ideias do KiTTY 0.76. Foi compilada duas vezes no mesmo dia; a segunda, atual, inclui os itens marcados com (2).

### Adicionado
- SSH 2, Telnet, Raw e serial, em abas
- Interface nova, em português do Brasil e inglês, com temas escuro e claro
- Sessões em pastas, com cor, busca e anotações
- **Salvar Favorito** no menu da aba, com usuário e senha (2)
- Menu da aba: editar, duplicar, reiniciar e fechar (2)
- Senhas cifradas pelo Windows (DPAPI)
- Chaves OpenSSH e `.ppk`, Pageant, agente do Windows e gerador de chaves
- Conferência da identidade do servidor
- Túneis locais, remotos e dinâmicos; proxy SOCKS5 e HTTP
- Painel de arquivos (SFTP)
- Comandos ao conectar, roteiro de login, comandos rápidos, anti-ociosidade
- Reconexão automática
- Importação de sessões do KiTTY e do PuTTY
- Bandeja, transparência, sempre visível, enrolar janela, tela cheia e proteção do teclado
- Codificações UTF-8, Windows-1252 e CP850

### Corrigido (2)
- Ctrl+V, Ctrl+Shift+V e Ctrl+Shift+C não funcionavam com textos de outros programas
- Ctrl+Shift+F2, F3 e outros, usados pelos comandos rápidos, acionavam o atalho sem Shift
- A janela podia não voltar da bandeja
- O terminal perdia o teclado depois de fechar um menu ou desenrolar a janela
- O campo de senha perdia o teclado ao clicar fora dele

### Removido em relação ao KiTTY 0.76
- SSH-1, Rlogin, SUPDUP, ZModem, encaminhamento X11, GSSAPI, impressão, imagem de fundo, ADB, Cygwin, editor, chat e as ferramentas separadas
