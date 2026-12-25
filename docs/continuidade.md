# Vetorim | Diário de desenvolvimento
Ação do mantenedor: nenhuma pendência registrada.
Versão em preparação para publicação pública.
Última aprovação: R — recuperação de edições.
Juiz funcional: APROVADO. Juiz de integridade: APROVADO.
Verificação R: 23 testes, build, Clippy e grafo aprovados.
Repositório: [AndreMurtaX/vetorim](https://github.com/AndreMurtaX/vetorim).

## Protocolo

O pedido de desenvolvimento contínuo abrange o produto descrito em V01–V07. Trabalhe em sequência, sem aguardar confirmação entre incrementos aprovados. Registre aqui o início, a validação, cada reprovação, a correção e a decisão. Atualize o resumo no topo a cada mudança de estado. Não registre uma execução como ativa apenas porque há uma tarefa planejada.

1. Defina um fluxo de usuário, critérios observáveis e casos negativos antes de editar. Escolha o menor incremento útil. Confira se já existe execução trabalhando nos mesmos arquivos.
2. Execute testes rápidos dirigidos, depois compile os aplicativos, verifique formatação, Clippy, suíte rápida, grafo e corpus conforme README. Use limites de tempo proporcionais. Se houver falha ou timeout, investigue sem repetir indefinidamente.
3. Dois subagentes independentes do implementador revisam em modo somente leitura. O juiz funcional tenta invalidar a experiência com sequências de entrada, limites e integração entre aplicações. O juiz de integridade tenta demonstrar perda de dados, incompatibilidade, falhas de persistência, acoplamentos ou regressões em V01–V07. Cada um informa APROVADO ou REPROVADO, evidências e limitações. Não envie a um juiz o parecer do outro antes da decisão.
4. Exija os dois votos favoráveis e verificações verdes sobre a mesma implementação. Na reprovação, corrija, acrescente teste de regressão e repita o julgamento. Sem parecer, marque pendente. Não reduza os critérios para obter aprovação.
5. Atualize documentação, exemplos e RAG quando aplicável. Avance diretamente. Se um item externo estiver bloqueado, preserve o registro e trabalhe em algo independente. Interrompa para decisões realmente necessárias, bloqueio geral ou conclusão. Sem gastos, publicação ou alterações destrutivas por iniciativa própria.

## Escopo de aceitação

Concluir exige criar, salvar, reabrir, editar e distribuir pelo Studio e CLI um jogo 2D jogável e uma animação interativa originais. Demonstrar equivalência de comportamento na prévia e Player em desktop e web, com wgpu, lyon, Stage, Sprite, MovieClip, timeline, eventos, compilador e VM. Verificar instruções de reprodução em ambiente limpo, documentação de autoria e exemplos recuperáveis por agentes. Registrar as plataformas efetivamente verificadas.

## Diário

### H — aprovada em 25/12/2026

Critérios de histórico e fechamento aprovados por dois revisores independentes por leitura. O funcional conferiu arraste único, limite de 50 passos e preservação de refazer após erro. Integridade conferiu ramificação, JSON salvo versus exportação e WM_CLOSE processado após entradas. A suíte passou com 13 testes incluindo janela oculta e salvamento temporário. O diálogo de descarte não teve validação manual. Encerramento forçado não está coberto.

### E — critérios antes de implementar

Duplicar objetos com ID único, deslocamento válido, ação própria remapeada e referências a terceiros preservadas. Reordenar um nível em ambas as direções. Ordem visual, clique e seleção devem coincidir. Testar limites, 512 objetos, histórico, persistência e ausência de alterações parciais.

E aprovada por ambos os juízes por leitura. O funcional conferiu autorreferências, ordem, seleção e limites. Integridade conferiu validação antes da troca da cena, persistência e histórico. 16 testes passaram. Ao ampliar a linguagem, mover a transformação de referências para o compilador.

### T — critérios antes de implementar

Permitir editar o deslocamento arrastando o destino, mostrar o destino visualmente, ajustar o período e testar ida e volta. Um arraste gera uma operação de histórico. Limites, início em pausa, persistência e regra de clique não podem regredir.

T, primeira rodada. Funcional aprovou. Integridade reprovou a divisão de arraste por Shift. Teclas sem ação agora são ignoradas antes da finalização. Regressão modifier_during_gesture adicionada.

T aprovada após correção. Juiz funcional e juiz de integridade confirmaram o filtro antes da finalização do gesto e o teste com Shift e Ctrl. 19 testes passaram. Revisão por leitura, sem interação manual.

### R — critérios para recuperação

Preservar o último rascunho válido após interrupção, recuperar sem sobrescrever o original, lidar com conteúdo inválido e falhas de gravação. Não recarregar automaticamente alterações descartadas. Validar isolamento de projetos e registrar o comportamento no guia.

R, primeira rodada. Funcional aprovou. Integridade detectou leitura de arquivos JSON estranhos e temporários após falha. A recuperação foi limitada aos nomes de sequência gerados e a escrita remove apenas o temporário que ela própria criou. Testes de arquivo estranho e falha de tamanho incluídos.

R aprovada na segunda rodada por ambos os juízes. Testes de isolamento, cópia inválida, falha de escrita, limpeza de temporários e encerramento simulados. A suíte de 23 testes e as verificações integradas passaram. Revisão por leitura, sem simular falha física do disco.
