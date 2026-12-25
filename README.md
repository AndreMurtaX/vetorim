# Vetorim 0.1 · Prévia para Windows

Ambiente em Rust para criar jogos 2D e animações vetoriais interativas. Esta prévia permite desenhar formas, animar trajetórias, atribuir ações de clique em JSON e distribuir cenas para o Player.

## Comece aqui

No Windows com Rust e as ferramentas de compilação MSVC, execute na pasta do projeto:

```powershell
cargo build --locked --workspace
.\Studio.cmd
```

Abra **Status.cmd** para acompanhar o [diário](docs/continuidade.md), alterações recentes e a execução local de `python -B tests/validar.py`. A janela consulta esses dados a cada cinco segundos. Ela não inicia agentes nem consulta o estado da conversa.

Abra **Studio.cmd** para editar a cena Lago ou **Player.cmd** para reproduzir a versão compilada. Os dois atalhos usam os executáveis de desenvolvimento existentes. Se ausentes, tentam compilá-los com Cargo. Depois de alterar código, use `cargo build --workspace --locked` para atualizar os binários.

## Primeira animação

1. No Studio, pressione **Espaço**. Clique na vela do barco para pausar o sol e clique novamente para retomá-lo.
2. Pressione **Espaço** para voltar à edição. Pressione **2** e arraste a nova elipse para a esquerda do sol.
3. Pressione **C** para alternar a cor e **A** para adicionar um movimento vertical. Teste a prévia com **Espaço** e clique na elipse.
4. Use **S** para guardar o projeto editável e **E** para exportar uma cópia executável pelo Player. Observe os nomes na barra inferior. Cada operação cria um arquivo novo no diretório de trabalho, com numeração independente por extensão.

**Ctrl+Z** desfaz e **Ctrl+Y** refaz na edição, com até 50 passos. Um arraste conta como um passo. O asterisco indica alterações desde o último JSON salvo. Ao fechar pelo X ou Alt+F4, escolha Não para voltar e salvar com S. Exportar não marca o projeto como salvo. A recuperação de emergência mantém as duas últimas cópias da sessão alterada, em intervalos de pelo menos dois segundos após a primeira alteração. Salvar, desfazer até o estado salvo ou fechar normalmente encerra essa sessão de recuperação.

### Recuperar após interrupção

Execute `.\Studio.cmd --recover examples\bola.json` com o caminho do projeto que estava aberto. Para a demonstração padrão use `.\Studio.cmd --recover`. Use o mesmo diretório de trabalho e a mesma grafia do caminho. O Studio procura em `.vetorim-recovery` a cópia válida mais recente de uma sessão interrompida desse projeto. A recuperação é sempre explícita. A cópia abre com asterisco. Salve com S para criar um JSON novo. Cópias de sessões interrompidas permanecem disponíveis para novas tentativas. Uma interrupção pode perder os últimos instantes, e a proteção requer gravação local disponível. Abrindo pelos atalhos, os rascunhos ficam na raiz do projeto. Para reabrir, arraste o JSON sobre Studio.cmd ou o arquivo .vplay sobre Player.cmd.

| Entrada no Studio | Efeito |
| --- | --- |
| Clique e arraste | Seleciona e move o objeto superior. |
| 1, 2, 3 | Adiciona retângulo, elipse ou triângulo. |
| + e - na fileira de números | Aumenta ou diminui as duas dimensões. |
| D, Page Up, Page Down | Duplica o objeto selecionado ou desloca uma camada para frente ou para trás. |
| C, Delete | Alterna a cor ou exclui a seleção. A exclusão é recusada se quebrar uma referência. |
| Botão direito, ← e → | Com objeto animado selecionado, arraste com o botão direito para definir o destino do centro. As setas encurtam ou alongam o ciclo em 100 ms. |
| A | Adiciona movimento e, se não houver ação, clique para pausar. Em objeto já animado, alterna o início automático. |
| Espaço | Alterna edição e prévia, reiniciando a cena. No Player, pausa ou retoma o relógio global. |

## Linha de comando

Use PowerShell na raiz. O primeiro comando abre um palco vazio. Para editar as propriedades detalhadas, consulte o [guia de autoria](docs/rag/guia.md).

```powershell
.\Studio.cmd examples\vazio.json
.\target\debug\vetorim-cli.exe check examples\bola.json
.\target\debug\vetorim-cli.exe build examples\bola.json bola.vplay
.\Player.cmd bola.vplay
```

O comando build recusa saídas existentes. O formato .vplay é JSON com instruções compiladas e não contém os scripts de origem. O arquivo não é um executável independente. A demonstração embutida no Player vem de examples/lago.vplay. Ao editar a demonstração, recompile a cena em um arquivo novo e confira a equivalência antes de substituir a cópia embutida.

## Desenvolvimento

Workspace Rust 2024, validado com Rust 1.99.1 no Windows x64 MSVC. Não é preciso instalar Python para usar os aplicativos. O backend gráfico atual usa GDI com buffer duplo, em janela fixa. A implementação de wgpu, lyon, WebAssembly e da hierarquia completa de MovieClips ainda está pendente. Consulte o [documento mestre](docs/arquitetura.md).

```powershell
cargo build --locked --workspace
cargo test --locked --workspace --lib --bins --tests
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
python -B tests/verificar.py
```

Para economizar tempo, durante edições locais use `cargo test -p vetorim-studio` ou selecione o pacote alterado. A verificação Python confere grafo e documentação. Com dependências em cache, Cargo também aceita --offline.

## Autoria assistida por IA

O [guia](docs/rag/guia.md) é a fonte dos trechos de recuperação. A busca lexical em Python 3 usa somente a biblioteca padrão. O [corpus JSONL](docs/rag/vetorim-v1.jsonl) contém um registro por tópico ou exemplo com id, version, source, title e text. Para indexação externa, filtre por versão e preserve a referência source. Não há serviço de embeddings ou modelo treinado incluído.

```powershell
python docs/rag/buscar.py "como animar e pausar com clique"
python docs/rag/buscar.py --jsonl docs/rag/vetorim-v1.jsonl
```

O segundo comando regenera o corpus. Exemplo de instrução para um agente com acesso ao projeto:

> Consulte os trechos de Vetorim v1 sobre forma, movimento e clique. Crie uma cena nova com um círculo que atravessa o palco e um botão que o pausa. Salve o JSON em arquivo novo, valide com vetorim-cli check e compile para .vplay. Informe os caminhos, o comportamento esperado e quais verificações foram executadas.
