<div align="center">

<img src="assets/icon.png" width="112" alt="Byte Cleaner" />

# Byte Cleaner

**Otimizador de memória RAM, limpeza de disco e monitor de hardware para desktop.**
Leve, nativo e de código aberto. Feito em Rust com Tauri 2.

[![CI](https://github.com/Byte-Code-Group/byte-cleaner/actions/workflows/ci.yml/badge.svg)](https://github.com/Byte-Code-Group/byte-cleaner/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Byte-Code-Group/byte-cleaner?include_prereleases&label=release)](https://github.com/Byte-Code-Group/byte-cleaner/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Platforms](https://img.shields.io/badge/plataformas-Windows%20%7C%20Linux%20%7C%20macOS-0ea5e9)
![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange?logo=rust)

[Download](#-download) · [Recursos](#-recursos) · [Como funciona](#-como-funciona) · [Segurança](#-segurança-e-privacidade) · [Compilar](#-compilar-a-partir-do-código)

<br/>

<img src="assets/screenshots/dashboard.png" alt="Painel do Byte Cleaner" width="860" />

</div>

---

## Sobre

O Byte Cleaner junta num app só o que normalmente exige três ou quatro ferramentas: liberar memória RAM, limpar arquivos inúteis, descobrir o que está ocupando o disco e ver tudo sobre o hardware do computador.

- **Leve:** instalador de cerca de 3 MB e baixo consumo de memória. Usa o WebView do próprio sistema, sem Electron.
- **Nativo:** o núcleo em Rust fala direto com as APIs do sistema operacional.
- **Transparente:** mostra o que vai apagar antes de apagar. Sem telemetria e sem conexão com a internet.
- **Multiplataforma:** Windows 10/11, Linux (X11 e Wayland) e macOS.

## ✨ Recursos

### Memória RAM
- Otimização com um clique, mostrando quanta memória foi liberada.
- Gráfico de uso em tempo real, pico da sessão e uso de swap.
- Lista dos programas que mais consomem memória, com opção de finalizar.

### Limpeza de disco
- Encontra caches de aplicativos e navegadores (Chrome, Edge, Brave, Firefox), arquivos temporários, miniaturas, logs, relatórios de erro, cache do Windows Update e lixeira.
- Cada categoria mostra o tamanho e a quantidade de arquivos. Você escolhe o que limpar.
- Visão geral do espaço de cada disco.

### Analisador de disco
- Calcula o tamanho de cada pasta, com navegação por subpastas e trilha de navegação.
- Lista os maiores arquivos e o uso por tipo (vídeos, imagens, código, compactados…).
- Abre qualquer item direto no gerenciador de arquivos.

### Informações do PC
- **Sistema:** versão, kernel, nome do computador, arquitetura e hora em que foi ligado.
- **Processador:** modelo, núcleos físicos e lógicos, frequência e uso por núcleo em tempo real.
- **GPU:** uso e memória de vídeo. Em placas NVIDIA também temperatura, consumo, clock, ventoinha e versão do driver.
- **Placa-mãe e fabricante**, memória instalada, discos (SSD/HDD, sistema de arquivos), adaptadores de rede (MAC, IPs, tráfego), bateria (carga, saúde, ciclos) e sensores de temperatura.

### Processos
- Tabela com todos os processos, busca, ordenação por nome, PID, CPU ou memória, e atualização automática.

### Bandeja do sistema e mini monitor
- Fechar a janela mantém o app rodando na bandeja.
- Clique no ícone para abrir o **mini monitor**: CPU, RAM, GPU, temperaturas, rede, espaço livre e botão de otimizar.
- Clique duplo abre o painel completo. O menu do ícone oferece abrir, mini monitor, otimizar e sair.

<div align="center">
<img src="assets/screenshots/mini.png" width="250" alt="Mini monitor" />
</div>

| Limpeza de disco | Analisador de disco |
|:---:|:---:|
| ![Limpeza](assets/screenshots/cleaner.png) | ![Analisador](assets/screenshots/analyzer.png) |
| **Memória RAM** | **Informações do PC** |
| ![Memória](assets/screenshots/memory.png) | ![Sistema](assets/screenshots/system.png) |

## 📦 Download

Baixe a versão mais recente em [**Releases**](https://github.com/Byte-Code-Group/byte-cleaner/releases).

| Sistema | Arquivo |
|---|---|
| Windows 10/11 | `.msi` ou `-setup.exe` |
| Debian, Ubuntu, Mint | `.deb` |
| Fedora, openSUSE, RHEL | `.rpm` |
| Qualquer distro Linux | `.AppImage` |
| macOS (Intel e Apple Silicon) | `.dmg` |

> Os instaladores ainda não têm assinatura digital. No Windows o SmartScreen pode mostrar um aviso: clique em **Mais informações → Executar assim mesmo**. No macOS, abra com o botão direito → **Abrir** na primeira vez.

## ⚙️ Como funciona

### Otimização de memória

| Sistema | O que é feito | Permissão |
|---|---|---|
| **Windows** | `EmptyWorkingSet` em todos os processos acessíveis. Como administrador, também grava a lista de páginas modificadas e limpa as listas *standby* via `NtSetSystemInformation`. | Usuário comum. Administrador para a limpeza completa. |
| **Linux** | `sync`, liberação do page cache, dentries e inodes (`/proc/sys/vm/drop_caches`) e compactação de memória. | Pede sua senha pelo polkit (`pkexec`). |
| **macOS** | `purge`. | Pede a senha de administrador. |

> **Quando vale a pena?** O sistema operacional usa a RAM livre como cache para acelerar o acesso a arquivos, e volta a preenchê-la com o tempo. A otimização ajuda principalmente quando a memória está quase cheia e o sistema começa a usar swap, ou antes de abrir programas pesados como jogos, editores de vídeo e máquinas virtuais.

### Coleta de dados do hardware

- CPU, memória, discos, rede, sensores e processos vêm da crate [`sysinfo`](https://crates.io/crates/sysinfo).
- GPUs NVIDIA são lidas pela NVML (a mesma biblioteca do `nvidia-smi`), carregada dinamicamente: o app funciona normalmente em máquinas sem NVIDIA.
- GPUs AMD e Intel são lidas pelo sysfs no Linux e pelas APIs do sistema no Windows.
- A bateria é lida pela crate [`starship-battery`](https://crates.io/crates/starship-battery).

## 🔒 Segurança e privacidade

**Privacidade**
- Nenhum dado sai do seu computador. O app não faz requisições de rede, não tem telemetria nem atualização automática.

**Limpeza segura**
- Só remove **arquivos comuns que pertencem ao seu usuário**. Sockets, pipes e links simbólicos nunca são tocados, então tmux, ssh-agent e afins continuam funcionando.
- **Nunca segue links simbólicos** e não entra em pastas de outros usuários. Isso impede que alguém, numa pasta compartilhada como `/tmp`, troque uma pasta por um link e faça o app apagar arquivos fora dela (ataque TOCTOU).
- Arquivos temporários só são apagados depois de **24 horas** sem uso, para não quebrar programas abertos.
- A lixeira vem **desmarcada** por padrão, e toda limpeza pede confirmação.
- Arquivos em uso são ignorados e aparecem como "protegidos".

**Aplicativo**
- A interface roda com uma *Content Security Policy* restritiva (`default-src 'self'`): nenhum script ou recurso externo é carregado.
- Todo texto vindo do sistema (nomes de arquivos, processos, dispositivos) é escapado antes de ser exibido.
- O comando de otimização no Linux é fixo no código: nenhuma entrada do usuário chega ao shell com privilégios de root.
- As janelas têm apenas as permissões do Tauri estritamente necessárias (`src-tauri/capabilities/default.json`).

Encontrou uma vulnerabilidade? Veja [SECURITY.md](SECURITY.md).

## 🛠️ Compilar a partir do código

**Requisitos**
- [Rust](https://rustup.rs) estável (1.80+)
- CLI do Tauri: `cargo install tauri-cli --version "^2" --locked`
- No Linux, as bibliotecas do WebKitGTK:

```bash
# Debian / Ubuntu
sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev

# Fedora
sudo dnf install webkit2gtk4.1-devel libappindicator-gtk3-devel librsvg2-devel
```

**Comandos**

```bash
git clone https://github.com/Byte-Code-Group/byte-cleaner
cd byte-cleaner/src-tauri

cargo tauri dev      # roda em modo desenvolvimento
cargo test           # testes
cargo tauri build    # gera os instaladores em target/release/bundle/
```

A interface é HTML, CSS e JavaScript puros em `ui/`, sem Node.js e sem etapa de build.

## 🧱 Arquitetura

```
byte-cleaner/
├── ui/                       Interface (servida pelo WebView)
│   ├── index.html            Janela principal
│   ├── mini.html             Mini monitor da bandeja
│   ├── css/                  Estilos
│   └── js/                   app.js, mini.js e common.js (gráficos, formatação, ícones)
└── src-tauri/                Núcleo em Rust
    ├── src/lib.rs            Comandos expostos à interface e ciclo de vida das janelas
    ├── src/monitor.rs        Telemetria em tempo real (CPU, RAM, GPU, rede, sensores)
    ├── src/info.rs           Informações estáticas do sistema
    ├── src/memory.rs         Otimização de RAM e processos (implementação por SO)
    ├── src/storage.rs        Limpeza de arquivos inúteis e analisador de disco
    ├── src/tray.rs           Ícone na bandeja, menu e mini janela
    ├── capabilities/         Permissões das janelas
    └── tauri.conf.json       Configuração do app e do empacotamento
```

A interface chama os comandos Rust com `invoke`. Operações demoradas (varredura de disco, otimização, lista de processos) rodam em threads separadas, então a janela nunca trava.

## 🚀 Publicar uma versão

1. Atualize `version` em `src-tauri/Cargo.toml` e `src-tauri/tauri.conf.json`.
2. Crie e envie a tag:
   ```bash
   git tag v0.2.0 && git push origin v0.2.0
   ```
3. O workflow [Release](.github/workflows/release.yml) compila para Windows, Linux e macOS e cria um rascunho em *Releases* com os instaladores. Revise e publique.

## 🗺️ Próximos passos

- [ ] Otimização automática quando a RAM passar de um limite
- [ ] Gerenciador de programas que iniciam com o sistema
- [ ] Busca de arquivos duplicados
- [ ] Assinatura digital dos instaladores
- [ ] Tema claro e interface em inglês

## 🤝 Contribuindo

Contribuições são bem-vindas.

1. Faça um fork e crie uma branch: `git checkout -b feat/minha-melhoria`
2. Rode `cargo test` e `cargo fmt` antes de enviar.
3. Abra um Pull Request explicando o que mudou e por quê.

Para mudanças grandes, abra uma *issue* antes para conversarmos.

## 📄 Licença

Distribuído sob a licença [MIT](LICENSE).

<div align="center">
<sub>Feito por <b>Byte Code Group</b></sub>
</div>
