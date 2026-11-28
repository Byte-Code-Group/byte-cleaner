# Política de segurança

## Versões suportadas

Apenas a versão mais recente publicada em [Releases](https://github.com/Byte-Code-Group/byte-cleaner/releases) recebe correções de segurança.

## Como reportar uma vulnerabilidade

**Não abra uma issue pública.** Use o recurso [Report a vulnerability](https://github.com/Byte-Code-Group/byte-cleaner/security/advisories/new) do GitHub, que mantém o relato privado.

Inclua:
- descrição do problema e impacto;
- passos para reproduzir;
- sistema operacional e versão do Byte Cleaner.

Respondemos em até 7 dias e avisamos quando a correção for publicada.

## Escopo

São especialmente relevantes:
- a limpeza de arquivos apagando algo fora das categorias exibidas;
- escalada de privilégios na otimização de memória (polkit, administrador);
- execução de código a partir de nomes de arquivos, processos ou dispositivos exibidos na interface.
