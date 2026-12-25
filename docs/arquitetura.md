# Vetorim — Documento mestre de arquitetura

O Vetorim é um ambiente de desenvolvimento de código aberto para criar jogos 2D e animações vetoriais interativas. O objetivo é permitir que um projeto criado no editor seja executado por um player independente em desktop e, futuramente, na web.

[Visão geral](../vetorim.md) · [Instruções para agentes](../AGENTS.md)

## Estado em 25/12/2026

A estrutura inicial está criada. Existem 12 diretórios de bibliotecas em `crates/` e três de aplicações em `apps/`, cada um com seu próprio `src/`. A raiz também contém `examples/`, `docs/` e `tests/`.

P01 foi aprovada como V07. Os 15 pacotes do workspace Rust 2024 têm implementação inicial. A prévia Windows x64 compila uma cena JSON em instruções tipadas, salva o documento de distribuição e reproduz a cena. Consulte o [guia de uso e testes](../README.md) e o [contrato de autoria v1](rag/guia.md).

### Limites da prévia 0.1

- O palco de 900 × 540 usa uma lista plana, formas sólidas, uma trajetória por objeto e seleção de cima para baixo. Ainda não há hierarquia completa de Stage, Sprite e MovieClip. Assets mantém uma paleta em memória.
- O compilador produz uma instrução por clique. O Player lê instruções serializadas em JSON. A VM delega play, pause, toggle e reset ao hospedeiro. Cada quadro processa entradas, avança o tempo e desenha. Não há linguagem geral ou bytecode binário nesta versão.
- Como wgpu e lyon estavam indisponíveis no ambiente de desenvolvimento, a janela Windows usa provisoriamente GDI e recebe primitivas geométricas. Isso permite testar o fluxo de autoria e reprodução antes da tesselação. V03 permanece como destino. A GPU, a web e outras plataformas não foram validadas.

## Decisões confirmadas

| ID | Decisão | Motivo e consequência |
| --- | --- | --- |
| V01 | Usar Rust e organizar os pacotes em um Cargo Workspace com o prefixo `vetorim-`. | As bibliotecas e aplicações poderão evoluir no mesmo projeto com responsabilidades identificáveis. |
| V02 | Separar Studio, Player e runtime. | O player deve conseguir executar o conteúdo sem carregar o editor. O runtime reúne as bibliotecas de execução compartilháveis. |
| V03 | Usar `lyon` para geometria e tesselação vetorial e `wgpu` para renderização acelerada por GPU. | A preparação das formas e o desenho na GPU têm responsabilidades distintas. A representação intermediária ainda precisa ser definida. |
| V04 | Organizar a cena em uma Display List com Stage, Sprite e MovieClip, com suporte a timeline e eventos. | A cena precisa representar hierarquia visual, animação ao longo do tempo e interação. A ordem de atualização ainda está aberta. |
| V05 | Manter compilador, bytecode e máquina virtual em pacotes independentes. | O bytecode constitui o contrato entre produção e execução de programas. A VM deve poder executar programas já compilados sem incorporar o compilador. |
| V06 | Prever execução em desktop e na web via WebAssembly. | Ao definir interfaces compartilhadas, considerar as diferenças de acesso a arquivos, entrada e apresentação de quadros nas duas plataformas. |
| V07 | Adotar o grafo P01 de 15 pacotes e 28 dependências internas, aprovado em 25/12/2026. | Compartilhar o motor sem acoplar a execução à GPU ou ao compilador. A CLI continua independente do motor. |

## Mapa dos pacotes

Os nomes e a disposição dos diretórios estão definidos. A divisão detalhada abaixo é uma proposta inicial para orientar o desenho das interfaces. As linhas não estabelecem dependências Cargo.

| Biblioteca em `crates/` | Responsabilidade prevista |
| --- | --- |
| `vetorim-core` | Tipos e operações fundamentais compartilhados por vários módulos. |
| `vetorim-engine` | Coordenar o ciclo de execução e a integração entre os subsistemas. |
| `vetorim-render` | Gerenciar recursos gráficos e emitir comandos de desenho com wgpu. |
| `vetorim-vector` | Representar caminhos e preparar a geometria vetorial com lyon. |
| `vetorim-display` | Manter a hierarquia visual, as transformações e a ordem de desenho. |
| `vetorim-timeline` | Controlar a reprodução e calcular as mudanças de quadro que o motor aplica à cena. |
| `vetorim-events` | Representar eventos e coordenar sua entrega aos destinatários. |
| `vetorim-compiler` | Traduzir scripts em bytecode e produzir diagnósticos. |
| `vetorim-bytecode` | Definir a representação dos programas e o conjunto de instruções compartilhado. |
| `vetorim-vm` | Executar instruções e manter o estado dos scripts. |
| `vetorim-assets` | Resolver referências a recursos e gerenciar seu carregamento e ciclo de vida. |
| `vetorim-format` | Definir como os dados de um projeto são lidos e gravados. |

| Aplicação em `apps/` | Responsabilidade prevista |
| --- | --- |
| `vetorim-studio` | Criar, editar e pré-visualizar projetos. |
| `vetorim-player` | Hospedar o runtime e executar conteúdo fora do editor. |
| `vetorim-cli` | Expor operações do projeto pela linha de comando. Os comandos ainda estão em aberto. |

## P01 — Grafo de dependências internas

**Aprovado em 25/12/2026 como V07.** Detalha V01 a V06 sem substituir decisões anteriores. O objetivo é compartilhar a execução entre Studio e Player, testar a lógica sem GPU e permitir ferramentas de compilação sem o runtime.

A tabela é a referência completa para as dependências diretas de produção. Cada linha aponta do consumidor para os pacotes cujas APIs ele usa. Uma dependência transitiva só aparece na linha se o consumidor também usar a API diretamente. Bibliotecas externas, testes e ferramentas de build ficam fora deste grafo.

| Pacote | Dependências internas diretas | Justificativa |
| --- | --- | --- |
| `vetorim-core` | — | Define identificadores, medidas de tempo e tipos matemáticos sem conhecer subsistemas. |
| `vetorim-bytecode` | — | Define instruções e programas sem tipos de cena ou plataforma. |
| `vetorim-compiler` | `vetorim-bytecode` | Emite programas no contrato compartilhado com a VM. |
| `vetorim-vm` | `vetorim-bytecode` | Interpreta instruções e expõe uma interface para chamadas ao hospedeiro. |
| `vetorim-assets` | `vetorim-core` | Associa identificadores de recurso a dados fornecidos pelo hospedeiro. |
| `vetorim-display` | `vetorim-core` | Usa identificadores de objetos e recursos, transformações e limites espaciais. |
| `vetorim-timeline` | `vetorim-core` | Calcula alterações por instante e identificador de alvo. |
| `vetorim-events` | `vetorim-core` | Representa alvos, coordenadas e instantes dos eventos. |
| `vetorim-vector` | `vetorim-core` | Usa pontos e transformações comuns para preparar caminhos e malhas com lyon. |
| `vetorim-format` | `vetorim-core`, `vetorim-bytecode` | Lê e grava referências e dados de cena, incluindo programas compilados quando presentes. |
| `vetorim-render` | `vetorim-core`, `vetorim-vector` | Usa transformações e malhas vetoriais para emitir desenhos com wgpu. |
| `vetorim-engine` | `vetorim-core`, `vetorim-format`, `vetorim-assets`, `vetorim-display`, `vetorim-timeline`, `vetorim-events`, `vetorim-vm`, `vetorim-vector` | Converte o documento em cena, resolve recursos, coordena tempo, eventos e scripts e prepara a geometria visível usando os tipos comuns. |
| `vetorim-studio` | `vetorim-format`, `vetorim-compiler`, `vetorim-engine`, `vetorim-render` | Edita e salva documentos, compila scripts e apresenta a prévia. |
| `vetorim-player` | `vetorim-format`, `vetorim-engine`, `vetorim-render` | Decodifica o conteúdo distribuído, executa a cena e apresenta os quadros. |
| `vetorim-cli` | `vetorim-format`, `vetorim-compiler` | Permite verificar a estrutura de documentos e compilar scripts sem abrir uma janela. |

### Como ler o grafo

Os recortes abaixo omitem o prefixo `vetorim-`. A seta significa **depende diretamente de**. A ordem de execução de um quadro é uma questão separada.

```mermaid
flowchart TD
    studio --> engine
    player --> engine
    studio --> render
    player --> render
    engine --> vector
    render --> vector
    render --> core
    engine --> core
    vector --> core
```

```mermaid
flowchart TD
    cli --> compiler
    cli --> format
    studio --> compiler
    studio --> format
    player --> format
    engine --> format
    engine --> vm
    compiler --> bytecode
    format --> bytecode
    vm --> bytecode
```

### Contratos entre os módulos

- **Cena e tempo.** A Display List mantém a hierarquia e identifica recursos por ID. O motor consulta a hierarquia para obter a rota de um evento, entrega essa rota ao módulo de eventos e aplica à cena as mudanças calculadas pela timeline. Assim, um MovieClip pode ter uma timeline associada sem que os dois módulos se importem mutuamente.
- **Scripts.** A VM define a interface do hospedeiro e o motor implementa a ponte para a cena. Uma chamada de script para iniciar um MovieClip chega ao motor por essa interface. O compilador e a VM compartilham apenas o contrato de bytecode.
- **Quadro.** O motor fornece ao aplicativo uma sequência ordenada de malhas e transformações. O aplicativo entrega esses dados ao renderizador usando os tipos comuns de geometria. O renderizador não precisa percorrer a cena. Tipos de wgpu ficam no lado gráfico. A tesselação com lyon continua acessível ao motor, portanto executar sem GPU ainda inclui a biblioteca vetorial.
- **Conteúdo.** Studio e Player decodificam dados com o módulo de formato. O motor recebe um documento em memória e centraliza sua conversão para evitar dois importadores diferentes. Isso acopla o motor ao modelo de documento. Se o formato em disco evoluir com frequência, reavaliar a fronteira e separar o modelo em memória da codificação. O acesso a disco ou à rede cabe ao hospedeiro.
- **Tipos comuns.** Manter no núcleo apenas tipos fundamentais compartilhados. Instruções pertencem ao bytecode, malhas ao módulo vetorial e regras de reprodução à timeline.

### Verificação e ordem de construção

Para revisar o grafo, siga também as dependências transitivas. O Player deve ficar livre de Studio e compilador. A CLI deve ficar livre de motor, VM e renderizador. O motor deve ficar livre do renderizador. Nenhuma biblioteca deve depender de uma aplicação. Compilador e VM não devem depender um do outro.

Uma ordem topológica possível, com o prefixo omitido, é a seguinte. Pacotes na mesma linha podem ser trabalhados independentemente depois das linhas anteriores.

1. `core`, `bytecode`
2. `assets`, `display`, `timeline`, `events`, `vector`, `compiler`, `vm`, `format`
3. `engine`, `render`, `cli`
4. `studio`, `player`

Execute `python -B tests/verificar.py` na raiz para comparar as dependências internas dos manifestos com a tabela. Verifique separadamente as árvores de dependências externas por alvo.

## Exemplo de integração proposto

Considere um MovieClip que começa a tocar quando o usuário clica em um Sprite. O exemplo ajuda a identificar os contratos entre módulos antes de definir APIs.

1. Na autoria, o Studio associa um script ao Sprite. O compilador traduz o script para o formato definido por `vetorim-bytecode`.
2. Na reprodução, o Player carrega a cena e os recursos. O Stage é a raiz visual. O Sprite é o alvo do clique e o MovieClip tem uma timeline própria.
3. O sistema de eventos encaminha o clique ao script. A VM solicita ao runtime que inicie a reprodução do MovieClip.
4. O motor aplica à cena as alterações calculadas pela timeline. A Display List determina a ordem visual, o módulo vetorial prepara a geometria necessária e o aplicativo encaminha o quadro ao renderizador.

Um critério de integração futuro é reproduzir a mesma interação na prévia do Studio e no Player com o mesmo resultado visual. O exemplo deixa em aberto se o clique afeta o quadro atual ou o seguinte.

## Decisões em aberto

| Área | Pergunta a resolver |
| --- | --- |
| Workspace | Definir a versão mínima de Rust e ampliar os alvos além de Windows x64 MSVC. |
| Cena e tempo | Como identificar objetos, sincronizar timelines e ordenar entrada, eventos, scripts e desenho? |
| Renderização | Qual contrato liga a cena à geometria e quais dados podem ser reutilizados entre quadros? |
| Scripts | Qual linguagem, modelo de valores, interface com o runtime e política de limites de execução usar? |
| Persistência | Como versionar projetos e bytecode e distinguir dados de autoria do conteúdo distribuído? |
| Plataformas | Quais sistemas desktop atender primeiro e quais operações ficam a cargo do navegador? |

## Continuidade

Recuperação local explícita após interrupção, histórico, proteção no fechamento, duplicação, ordenação e edição de trajetória e período estão implementados. Consulte o [diário](continuidade.md) para o avanço e os pareceres. Integrar lyon e wgpu quando as dependências estiverem disponíveis. Manter a equivalência entre prévia e Player como teste de regressão.

Ao revisar uma decisão, mantenha seu identificador histórico e registre a substituição com data, justificativa e impacto. Promova propostas à seção de decisões confirmadas somente quando forem aceitas. Mantenha o estado da implementação separado das metas.
