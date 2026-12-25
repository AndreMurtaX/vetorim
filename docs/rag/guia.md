# Vetorim 0.1 — Guia de autoria para agentes

## inicio | Criar um projeto, cena ou animação do zero

Gere um único arquivo JSON UTF-8 de autoria no formato Vetorim versão 1. Use apenas campos documentados. Não gere o campo code. Comece com examples/vazio.json, adapte examples/bola.json para movimento e consulte examples/lago.json para camadas. Confira o resultado com vetorim-cli check antes de entregar. Para uma cena estática mínima use `{"version":1,"background":"#182439","objects":[]}`. Não invente APIs de JavaScript, física, áudio, texto, câmera ou hierarquias.

## forma | Desenho, geometria, tamanho, cor e camadas

Em Vetorim v1, o palco mede 900 × 540. A origem é o canto superior esquerdo. X cresce para a direita e Y para baixo. A raiz contém version igual a 1, background em #RRGGBB e objects em ordem do fundo para a frente. Cada objeto tem id único com 1 a 64 letras ASCII, números ou sublinhados, shape (rect, ellipse ou triangle), pos (canto superior esquerdo), size (largura x e altura y) e color em #RRGGBB. pos e size são pares de inteiros {"x":10,"y":20}. O triângulo aponta para cima. Para um círculo use ellipse com largura igual à altura. O último objeto sob o ponteiro recebe o clique, mesmo quando não possui ação.

## movimento | Animar, trajetória, velocidade, timeline e pausa inicial

No objeto Vetorim v1, adicione `"motion":{"delta":{"x":440,"y":0},"period_ms":2400,"playing":true}`. O centro se desloca 440 pixels para a direita em 1200 ms e volta em mais 1200 ms, com suavização senoidal. delta é relativo a pos. Um y negativo sobe. Use playing false para aguardar play ou toggle. Confira se a caixa inteira cabe no palco em ambas as extremidades. Cada objeto possui no máximo uma trajetória de ida e volta.

## clique | Interatividade, botão, iniciar, pausar, retomar e reiniciar

Em Vetorim v1, adicione `"on_click":"toggle bola"` ao objeto clicável. O destino bola precisa existir e ter motion. Pode ser o próprio objeto. play retoma, pause congela, toggle alterna e reset volta ao início e pausa. Uma instrução por clique, sem parênteses ou pontuação. Exemplo completo em examples/bola.json. Clique na bola para pausar e retomar. Clique no retângulo para reiniciar e depois na bola para continuar.

## recuperar | Recuperação local após interrupção no Windows

Na raiz do Vetorim use `.\Studio.cmd --recover examples\bola.json` com o mesmo caminho do projeto interrompido. Para Lago embutido omita o caminho. O Studio procura a cópia válida mais recente em .vetorim-recovery. Apenas sessões interrompidas ficam disponíveis. A cópia recuperada tem alterações pendentes. Pressione S para criar um projeto novo, valide o JSON e só depois exporte. A pasta de recuperação é privada e não deve entrar no material distribuído.

## validar | Diagnóstico, erros, limites e exportação para o Player

A partir da raiz do Vetorim, execute `cargo run -q -p vetorim-cli -- check examples/bola.json` e depois `cargo run -q -p vetorim-cli -- build examples/bola.json bola.vplay`. Use um nome novo para cada saída. Execute `cargo run -q -p vetorim-player -- bola.vplay`. Nunca edite manualmente o programa compilado. Limites v1 de leitura de 2.000.000 bytes e 512 objetos. Posições e deslocamentos inteiros de -10000 a 10000, dimensões de 1 a 10000 e período de 100 a 3600000 ms. Rejeite IDs duplicados, cores inválidas e ações sem alvo animado. O validador não detecta objetos invisíveis por sobreposição ou fora do palco.
