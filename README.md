<div align="center">
  <img src="assets/icon.png" width="96" alt="Byte Cleaner" />
  <h1>Byte Cleaner</h1>
  <p><b>Otimizador de memória RAM, limpeza de disco e monitor de hardware</b><br/>
  Feito em Rust com <a href="https://tauri.app">Tauri 2</a> · Windows, Linux e macOS</p>
</div>

![Painel](assets/screenshots/dashboard.png)

## Recursos

| | |
|---|---|
| **Otimização de RAM** | Libera memória com um clique. No Windows esvazia o *working set* dos processos e limpa a lista *standby* (como administrador). No Linux grava os buffers e libera o page cache via `pkexec`. No macOS usa `purge`. |
| **Limpeza de disco** | Encontra caches de aplicativos e navegadores, arquivos temporários, miniaturas, relatórios de erro, cache do Windows Update e lixeira. Você escolhe o que apagar. |
| **Analisador de disco** | Mostra quais pastas e arquivos ocupam mais espaço, com navegação por subpastas, os maiores arquivos e o uso por tipo (vídeos, imagens, código…). |
| **Processos** | Lista os programas em execução, com uso de CPU e memória, busca, ordenação e opção de finalizar. |
| **Informações do PC** | Sistema operacional, processador (uso por núcleo), placa-mãe, memória, GPUs (uso, VRAM, temperatura, consumo e clock em NVIDIA), discos, rede, bateria e sensores de temperatura. |
| **Mini monitor** | Janela compacta que abre pelo ícone na bandeja do sistema, com CPU, RAM, GPU, temperaturas, rede e botão de otimizar. |
| **Bandeja do sistema** | Fechar a janela mantém o app rodando na bandeja. Clique no ícone para o mini monitor, clique duplo para o painel completo. |

<p align="center">
  <img src="assets/screenshots/mini.png" width="260" alt="Mini monitor" />
</p>

| Limpeza | Analisador de disco |
|---|---|
| ![Limpeza](assets/screenshots/cleaner.png) | ![Analisador](assets/screenshots/analyzer.png) |
| **Memória RAM** | **Informações do PC** |
| ![Memória](assets/screenshots/memory.png) | ![Sistema](assets/screenshots/system.png) |

## Download

Baixe o instalador na página de [Releases](https://github.com/Byte-Code-Group/byte-cleaner/releases): `.msi`/`.exe` para Windows, `.deb`/`.rpm`/`.AppImage` para Linux e `.dmg` para macOS.

## Compilar a partir do código

Requisitos: [Rust](https://rustup.rs) estável e a CLI do Tauri (`cargo install tauri-cli --version "^2"`).

No Linux, instale também as dependências do WebKitGTK:

```bash
# Debian/Ubuntu
sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
# Fedora
sudo dnf install webkit2gtk4.1-devel libappindicator-gtk3-devel librsvg2-devel
```

```bash
git clone https://github.com/Byte-Code-Group/byte-cleaner
cd byte-cleaner/src-tauri
cargo tauri dev      # modo desenvolvimento
cargo tauri build    # gera os instaladores em src-tauri/target/release/bundle
cargo test           # testes
```

Não há etapa de build do frontend: a interface é HTML/CSS/JS puro em `ui/`.

## Estrutura

```
ui/                    Interface (janela principal e mini monitor)
  index.html, mini.html
  css/  js/
src-tauri/
  src/lib.rs           Comandos expostos à interface e ciclo de vida das janelas
  src/monitor.rs       Telemetria em tempo real (CPU, RAM, GPU, rede, sensores)
  src/info.rs          Informações estáticas do sistema
  src/memory.rs        Otimização de RAM e processos (por plataforma)
  src/storage.rs       Limpeza de arquivos inúteis e analisador de disco
  src/tray.rs          Ícone na bandeja, menu e mini janela
```

## Como a otimização funciona

- **Windows:** `EmptyWorkingSet` em todos os processos acessíveis. Executando como administrador, também grava a lista de páginas modificadas e limpa as listas *standby* (`NtSetSystemInformation`), que é onde fica a maior parte da memória “em cache”.
- **Linux:** `sync`, `echo 3 > /proc/sys/vm/drop_caches` e compactação de memória. Isso exige root, então o sistema pede sua senha (polkit).
- **macOS:** `purge`, com pedido de senha de administrador.

Liberar cache não acelera o computador por mágica: o sistema volta a usar a memória livre como cache com o tempo. A otimização ajuda principalmente antes de abrir programas pesados ou quando a RAM está quase cheia e o sistema começa a usar swap.

## Segurança da limpeza

- Só apaga **arquivos comuns do próprio usuário**, nunca sockets, pipes ou links (não quebra tmux, ssh-agent etc.).
- Arquivos temporários só são removidos depois de **24 horas** sem uso.
- A lixeira vem **desmarcada** por padrão.
- Arquivos em uso são ignorados e contados como “protegidos”.

## Licença

[MIT](LICENSE) © Byte Code Group
