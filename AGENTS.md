# The Vetorim Project

Estas instruções se aplicam ao projeto inteiro. Use a raiz que contém este arquivo como referência para os caminhos.

## Ao iniciar uma sessão

1. Leia [vetorim.md](vetorim.md) e o [documento mestre de arquitetura](docs/arquitetura.md). Consulte também as instruções locais dos diretórios que serão alterados.
2. Confira no disco o estado dos arquivos relevantes. Se houver divergência entre a documentação e a implementação, identifique a diferença antes de decidir como proceder.
3. Delimite a tarefa pelo pedido atual. Os próximos passos sugeridos na documentação não autorizam sua execução automática.

## Desenvolvimento contínuo

Consulte [o diário](docs/continuidade.md) e seu protocolo de revisão independente. Mantenha o resumo e a necessidade de ação do usuário atualizados. Para acompanhar use Status.cmd. Execute a verificação integrada com `python -B tests/validar.py` para registrar atividade no painel. O pedido de trabalho contínuo autoriza avançar após as aprovações dentro do escopo registrado.

## Ao trabalhar

- Para autoria de cenas, consulte [o guia v1](docs/rag/guia.md) e os exemplos. Valide o JSON com `vetorim-cli check`. Ao mudar o formato, atualize exemplos e guia, regenere o JSONL e execute `python -B tests/verificar.py`.
- Priorize testes curtos do fluxo alterado. Para a suíte rápida use `cargo test --locked --workspace --lib --bins --tests`. Evite testes prolongados sem uma hipótese concreta.

- Use **Vetorim** para o produto e o prefixo `vetorim-` nos nomes dos pacotes Cargo. Mantenha os caminhos do projeto portáveis.
- Preserve as alterações existentes do usuário. Evite mudanças sem relação com a tarefa.
- Consulte as decisões confirmadas antes de alterar os limites entre editor, player e runtime ou entre compilador, bytecode e VM.
- Diferencie propostas de decisões aceitas. Se uma escolha em aberto afetar uma interface compartilhada, explicite as alternativas e o impacto antes de tratá-la como estável.

## Ao concluir

- Valide o que mudou. Para documentação, confira links e caminhos. Quando houver workspace Cargo, use as verificações e os testes pertinentes aos pacotes afetados.
- Quando mudar a arquitetura, atualize o documento mestre na mesma tarefa. Registre a decisão, o motivo, as consequências e o que ela substitui. Atualize o estado da implementação quando uma etapa for concluída.
- Informe o que foi alterado, quais verificações foram executadas e o que permanece pendente. Não declare suporte a uma plataforma sem indicar como foi verificado.
