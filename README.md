<p align="center">
  <img src="https://capsule-render.vercel.app/api?type=waving&color=0:0a0f0c,50:141a17,100:3fd68c&height=200&section=header&text=Byte%20Cleaner&fontSize=60&fontColor=e6efe9&fontAlignY=36&desc=RAM%2C%20disco%20e%20hardware%20num%20app%20s%C3%B3&descSize=18&descAlignY=56&descColor=3fd68c&animation=fadeIn" width="100%" alt="Byte Cleaner" />
</p>

<p align="center">
  <img src="assets/icon.png" width="104" alt="Ícone do Byte Cleaner" />
</p>

<p align="center">
  <img src="https://readme-typing-svg.demolab.com?font=JetBrains+Mono&weight=600&size=20&duration=2600&pause=900&color=3FD68C&center=true&vCenter=true&width=620&lines=Otimize+a+RAM+com+um+clique;Limpe+caches+e+tempor%C3%A1rios;Descubra+o+que+lota+o+disco;~3+MB.+Sem+Electron.+Sem+telemetria." alt="Otimize a RAM · Limpe o disco · ~3 MB, sem Electron" />
</p>

<p align="center">
  <a href="https://github.com/Byte-Code-Group/byte-cleaner/releases"><img src="https://img.shields.io/github/v/release/Byte-Code-Group/byte-cleaner?include_prereleases&style=for-the-badge&color=3fd68c&labelColor=0a0f0c&label=release" alt="Release" /></a>
  <a href="https://github.com/Byte-Code-Group/byte-cleaner/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Byte-Code-Group/byte-cleaner/ci.yml?style=for-the-badge&labelColor=0a0f0c&label=CI" alt="CI" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licen%C3%A7a-MIT-3fd68c?style=for-the-badge&labelColor=0a0f0c" alt="Licença MIT" /></a>
  <img src="https://img.shields.io/badge/Windows%20%C2%B7%20Linux%20%C2%B7%20macOS-3fd68c?style=for-the-badge&labelColor=0a0f0c" alt="Windows, Linux e macOS" />
  <img src="https://img.shields.io/badge/Rust-1.80%2B-3fd68c?style=for-the-badge&logo=rust&logoColor=e6efe9&labelColor=0a0f0c" alt="Rust 1.80+" />
</p>

<p align="center">
  <a href="#-download"><b>⬇️ Download</b></a> ·
  <a href="#-recursos">Recursos</a> ·
  <a href="#%EF%B8%8F-como-funciona">Como funciona</a> ·
  <a href="#-seguran%C3%A7a-e-privacidade">Segurança</a> ·
  <a href="#%EF%B8%8F-compilar-a-partir-do-c%C3%B3digo">Compilar</a>
</p>

<p align="center">
  <img src="assets/screenshots/dashboard.png" alt="Painel do Byte Cleaner" width="860" />
</p>

---

## 💡 Sobre

O Byte Cleaner junta num app só o que normalmente exige três ou quatro ferramentas: liberar memória RAM, limpar arquivos inúteis, descobrir o que está ocupando o disco e ver tudo sobre o hardware do computador.

<table>
  <tr>
    <td width="25%" align="center" valign="top">
      <h3>🪶 Leve</h3>
      Instalador de ~3 MB e baixo consumo de memória. Usa o WebView do sistema, sem Electron.
    </td>
    <td width="25%" align="center" valign="top">
      <h3>⚙️ Nativo</h3>
      O núcleo em Rust fala direto com as APIs do sistema operacional.
    </td>
    <td width="25%" align="center" valign="top">
      <h3>🔍 Transparente</h3>
      Mostra o que vai apagar antes de apagar. Sem telemetria e sem internet.
    </td>
    <td width="25%" align="center" valign="top">
      <h3>🖥️ Multiplataforma</h3>
      Windows 10/11, Linux (X11 e Wayland) e macOS.
    </td>
  </tr>
</table>

## ✨ Recursos

<details open>
<summary><b>🧠 Memória RAM</b></summary>

- Otimização com um clique, mostrando quanta memória foi liberada.
- Gráfico de uso em tempo real, pico da sessão e uso de swap.
- Lista dos programas que mais consomem memória, com opção de finalizar.

</details>

<details open>
<summary><b>🧹 Limpeza de disco</b></summary>

- Encontra caches de aplicativos e navegadores (Chrome, Edge, Brave, Firefox), arquivos temporários, miniaturas, logs, relatórios de erro, cache do Windows Update e lixeira.
- Cada categoria mostra o tamanho e a quantidade de arquivos. Você escolhe o que limpar.
- Visão geral do espaço de cada disco.

</details>

<details open>
<summary><b>📊 Analisador de disco</b></summary>

- Calcula o tamanho de cada pasta, com navegação por subpastas e trilha de navegação.
- Lista os maiores arquivos e o uso por tipo (vídeos, imagens, código, compactados…).
- Abre qualquer item direto no gerenciador de arquivos.

</details>

<details open>
<summary><b>🖥️ Informações do PC</b></summary>

- **Sistema:** versão, kernel, nome do computador, arquitetura e hora em que foi ligado.
- **Processador:** modelo, núcleos físicos e lógicos, frequência e uso por núcleo em tempo real.
- **GPU:** uso e memória de vídeo. Em placas NVIDIA também temperatura, consumo, clock, ventoinha e versão do driver.
- **Placa-mãe e fabricante**, memória instalada, discos (SSD/HDD, sistema de arquivos), adaptadores de rede (MAC, IPs, tráfego), bateria (carga, saúde, ciclos) e sensores de temperatura.

</details>

<details open>
<summary><b>📋 Processos</b></summary>

- Tabela com todos os processos, busca, ordenação por nome, PID, CPU ou memória, e atualização automática.

</details>

<details open>
<summary><b>📌 Bandeja do sistema e mini monitor</b></summary>

- Fechar a janela mantém o app rodando na bandeja.
- Clique no ícone para abrir o **mini monitor**: CPU, RAM, GPU, temperaturas, rede, espaço livre e botão de otimizar.
- Clique duplo abre o painel completo. O menu do ícone oferece abrir, mini monitor, otimizar e sair.

</details>

### 📸 Telas

| Limpeza de disco | Analisador de disco |
|:---:|:---:|
| ![Limpeza](assets/screenshots/cleaner.png) | ![Analisador](assets/screenshots/analyzer.png) |
| **Memória RAM** | **Informações do PC** |
| ![Memória](assets/screenshots/memory.png) | ![Sistema](assets/screenshots/system.png) |

<p align="center">
  <img src="assets/screenshots/mini.png" width="250" alt="Mini monitor" />
  <br /><sub>Mini monitor da bandeja</sub>
</p>

## 📦 Download

Baixe a versão mais recente em [**Releases**](https://github.com/Byte-Code-Group/byte-cleaner/releases).

| Sistema | Arquivo |
|---|---|
| 🪟 Windows 10/11 | `.msi` ou `-setup.exe` |
| 🐧 Debian, Ubuntu, Mint | `.deb` |
| 🎩 Fedora, openSUSE, RHEL | `.rpm` |
| 📦 Qualquer distro Linux | `.AppImage` |
| 🍎 macOS (Intel e Apple Silicon) | `.dmg` |

> [!NOTE]
> Os instaladores ainda não têm assinatura digital. No Windows o SmartScreen pode mostrar um aviso: clique em **Mais informações → Executar assim mesmo**. No macOS, abra com o botão direito → **Abrir** na primeira vez.

## ⚙️ Como funciona

### Otimização de memória

| Sistema | O que é feito | Permissão |
|---|---|---|
| **Windows** | `EmptyWorkingSet` em todos os processos acessíveis. Como administrador, também grava a lista de páginas modificadas e limpa as listas *standby* via `NtSetSystemInformation`. | Usuário comum. Administrador para a limpeza completa. |
| **Linux** | `sync`, liberação do page cache, dentries e inodes (`/proc/sys/vm/drop_caches`) e compactação de memória. | Pede sua senha pelo polkit (`pkexec`). |
| **macOS** | `purge`. | Pede a senha de administrador. |

> [!TIP]
> **Quando vale a pena?** O sistema operacional usa a RAM livre como cache para acelerar o acesso a arquivos, e volta a preenchê-la com o tempo. A otimização ajuda principalmente quando a memória está quase cheia e o sistema começa a usar swap, ou antes de abrir programas pesados como jogos, editores de vídeo e máquinas virtuais.

### Coleta de dados do hardware

- CPU, memória, discos, rede, sensores e processos vêm da crate [`sysinfo`](https://crates.io/crates/sysinfo).
- GPUs NVIDIA são lidas pela NVML (a mesma biblioteca do `nvidia-smi`), carregada dinamicamente: o app funciona normalmente em máquinas sem NVIDIA.
- GPUs AMD e Intel são lidas pelo sysfs no Linux e pelas APIs do sistema no Windows.
- A bateria é lida pela crate [`starship-battery`](https://crates.io/crates/starship-battery).

### Arquitetura

```mermaid
flowchart LR
    UI["ui/<br/>HTML + CSS + JS<br/>(WebView do sistema)"] -- invoke --> CMD["lib.rs<br/>comandos Tauri"]
    CMD --> MON["monitor.rs<br/>telemetria ao vivo"]
    CMD --> INFO["info.rs<br/>dados do sistema"]
    CMD --> MEM["memory.rs<br/>otimização de RAM"]
    CMD --> STO["storage.rs<br/>limpeza e analisador"]
    CMD --> TRAY["tray.rs<br/>bandeja e mini monitor"]
    MON & INFO & MEM & STO --> OS[("APIs do SO<br/>sysinfo · NVML · sysfs")]

    classDef no fill:#141a17,stroke:#3fd68c,stroke-width:2px,color:#e6efe9;
    class UI,CMD,MON,INFO,MEM,STO,TRAY,OS no;
```

A interface chama os comandos Rust com `invoke`. Operações demoradas (varredura de disco, otimização, lista de processos) rodam em threads separadas, então a janela nunca trava.

<details>
<summary><b>🧱 Estrutura de pastas</b></summary>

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

</details>

## 🔒 Segurança e privacidade

<table>
  <tr>
    <td width="33%" valign="top">
      <h4>🕵️ Privacidade</h4>
      Nenhum dado sai do seu computador. O app não faz requisições de rede, não tem telemetria nem atualização automática.
    </td>
    <td width="33%" valign="top">
      <h4>🧹 Limpeza segura</h4>
      Só apaga arquivos comuns do seu usuário, nunca segue links simbólicos e espera 24 h antes de remover temporários.
    </td>
    <td width="33%" valign="top">
      <h4>🧱 App blindado</h4>
      CSP restritiva, todo texto do sistema escapado e permissões mínimas do Tauri.
    </td>
  </tr>
</table>

<details>
<summary><b>Detalhes da limpeza segura</b></summary>

- Só remove **arquivos comuns que pertencem ao seu usuário**. Sockets, pipes e links simbólicos nunca são tocados, então tmux, ssh-agent e afins continuam funcionando.
- **Nunca segue links simbólicos** e não entra em pastas de outros usuários. Isso impede que alguém, numa pasta compartilhada como `/tmp`, troque uma pasta por um link e faça o app apagar arquivos fora dela (ataque TOCTOU).
- Arquivos temporários só são apagados depois de **24 horas** sem uso, para não quebrar programas abertos.
- A lixeira vem **desmarcada** por padrão, e toda limpeza pede confirmação.
- Arquivos em uso são ignorados e aparecem como "protegidos".

</details>

<details>
<summary><b>Detalhes do aplicativo</b></summary>

- A interface roda com uma *Content Security Policy* restritiva (`default-src 'self'`): nenhum script ou recurso externo é carregado.
- Todo texto vindo do sistema (nomes de arquivos, processos, dispositivos) é escapado antes de ser exibido.
- O comando de otimização no Linux é fixo no código: nenhuma entrada do usuário chega ao shell com privilégios de root.
- As janelas têm apenas as permissões do Tauri estritamente necessárias (`src-tauri/capabilities/default.json`).

</details>

Encontrou uma vulnerabilidade? Veja [SECURITY.md](SECURITY.md).

## 🛠️ Compilar a partir do código

<p>
  <img src="https://skillicons.dev/icons?i=rust,tauri,html,css,js,githubactions&theme=dark" alt="Rust, Tauri, HTML, CSS, JavaScript, GitHub Actions" />
</p>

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

<p align="center">
  <a href="https://github.com/Byte-Code-Group"><img src="https://raw.githubusercontent.com/Byte-Code-Group/.github/main/assets/logo.png" width="64" alt="Byte Code Group" /></a>
  <br />
  <sub>Feito pela <a href="https://www.bytecodegroup.com.br"><b>Byte Code Group</b></a></sub>
</p>

<p align="center">
  <img src="https://capsule-render.vercel.app/api?type=waving&color=0:3fd68c,50:141a17,100:0a0f0c&height=110&section=footer" width="100%" alt="" />
</p>
