# language: pt

# Referência principal: Relatório de Features do Projeto, seção 6.3.
# Referências complementares: seções 6.1 e 6.2 e issue #118.
@backend @mobile @isolated_database @material_organization
Funcionalidade: Organização de materiais por disciplina

  Como estudante
  Quero encontrar materiais organizados por disciplina
  Para localizar conteúdos rapidamente

  Regra: A organização deve respeitar as disciplinas da grade curricular do contexto acadêmico

    Cenário: Visualizar as disciplinas disponíveis para consulta
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E a grade curricular do contexto acadêmico possui as disciplinas "Cálculo I", "Álgebra Linear" e "Física I"
      Quando o estudante acessa a organização de materiais por disciplina
      Então as disciplinas da grade curricular são apresentadas para consulta
      E o estudante pode selecionar uma disciplina para visualizar seus materiais

    Cenário: Não apresentar disciplinas de outro contexto acadêmico
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E a grade curricular desse contexto possui a disciplina "Cálculo I"
      E existe a disciplina "Direito Constitucional" em outro contexto acadêmico
      Quando o estudante acessa a organização de materiais por disciplina
      Então a disciplina "Cálculo I" é apresentada
      E a disciplina "Direito Constitucional" não é apresentada

  Regra: Cada material deve estar associado a uma disciplina compatível com seu contexto acadêmico

    Cenário: Associar um material publicado a uma disciplina compatível
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E existe o material publicado "Resumo de Cálculo I" associado à disciplina "Álgebra Linear"
      E a disciplina "Cálculo I" pertence à grade curricular do contexto acadêmico
      E o integrante pode alterar a disciplina no CA ativo
      Quando esse integrante associa "Resumo de Cálculo I" à disciplina "Cálculo I"
      Então a alteração da disciplina é confirmada
      E o material "Resumo de Cálculo I" aparece na disciplina "Cálculo I"
      E o material "Resumo de Cálculo I" deixa de aparecer na disciplina "Álgebra Linear"

    Cenário: Recusar associação com disciplina de outro contexto acadêmico
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E existe o material publicado "Resumo de Cálculo I" associado à disciplina "Cálculo I"
      E a disciplina "Álgebra Linear" pertence à grade curricular do contexto acadêmico
      E existe a disciplina "Direito Constitucional" em outro contexto acadêmico
      E o integrante pode alterar a disciplina no CA ativo
      Quando esse integrante tenta associar "Resumo de Cálculo I" à disciplina "Direito Constitucional" de outro CA
      Então a alteração é recusada por disciplina incompatível
      E o material "Resumo de Cálculo I" aparece na disciplina "Cálculo I"

    Cenário: Manter a associação do material após uma nova consulta
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E o material publicado "Resumo de Cálculo I" está associado à disciplina "Cálculo I"
      Quando o estudante acessa a organização de materiais por disciplina
      E seleciona a disciplina "Cálculo I"
      Então o material "Resumo de Cálculo I" é apresentado
      Quando o estudante sai da organização de materiais
      E acessa novamente a organização de materiais por disciplina
      E seleciona novamente a disciplina "Cálculo I"
      Então o material "Resumo de Cálculo I" continua associado à disciplina
      E permanece disponível para consulta

  Regra: A consulta deve apresentar somente os materiais publicados associados à disciplina selecionada

    Cenário: Consultar materiais de uma disciplina
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E existem os materiais publicados "Resumo de Cálculo I" e "Exercícios de Cálculo I" associados à disciplina "Cálculo I"
      E existe o material publicado "Resumo de Álgebra Linear" associado à disciplina "Álgebra Linear"
      Quando o estudante seleciona a disciplina "Cálculo I"
      Então o material "Resumo de Cálculo I" é apresentado
      E o material "Exercícios de Cálculo I" é apresentado
      E o material "Resumo de Álgebra Linear" não é apresentado nessa consulta

    Cenário: Organizar materiais de diferentes formatos na mesma disciplina
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E existe o material publicado "Resumo de Cálculo I" no formato PDF
      E existe o material publicado "Aula de Cálculo I" no formato de link
      E ambos estão associados à disciplina "Cálculo I"
      Quando o estudante seleciona a disciplina "Cálculo I"
      Então o material "Resumo de Cálculo I" é apresentado
      E o material "Aula de Cálculo I" é apresentado
      E ambos ficam disponíveis na organização da disciplina

    Cenário: Não apresentar materiais arquivados
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E existe o material publicado "Resumo de Cálculo I" associado à disciplina "Cálculo I"
      E existe o material arquivado "Lista antiga de Cálculo I" associado à disciplina "Cálculo I"
      Quando o estudante consulta os materiais da disciplina "Cálculo I"
      Então o material "Resumo de Cálculo I" é apresentado
      E o material "Lista antiga de Cálculo I" não é apresentado

    Cenário: Atualizar os materiais ao selecionar outra disciplina
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E existe o material publicado "Resumo de Cálculo I" associado à disciplina "Cálculo I"
      E existe o material publicado "Resumo de Álgebra Linear" associado à disciplina "Álgebra Linear"
      E o estudante está consultando os materiais de "Cálculo I"
      Quando o estudante seleciona a disciplina "Álgebra Linear"
      Então o material "Resumo de Álgebra Linear" é apresentado
      E o material "Resumo de Cálculo I" não é apresentado na consulta atual

    Cenário: Retornar à lista de disciplinas e consultar outra disciplina
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E existem materiais publicados associados às disciplinas "Cálculo I" e "Álgebra Linear"
      E o estudante está consultando os materiais de "Cálculo I"
      Quando o estudante retorna à lista de disciplinas
      E seleciona "Álgebra Linear"
      Então são apresentados os materiais associados à disciplina "Álgebra Linear"
      E os materiais de "Cálculo I" não são apresentados nessa consulta

    Cenário: Acessar um material a partir da organização por disciplina
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E existe o material publicado "Resumo de Cálculo I" associado à disciplina "Cálculo I"
      Quando o estudante seleciona a disciplina "Cálculo I"
      E seleciona o material "Resumo de Cálculo I"
      Então o material selecionado fica disponível para acesso
      E sua associação com a disciplina "Cálculo I" é mantida

    Cenário: Consultar uma disciplina sem materiais publicados
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E a disciplina "Física I" pertence à grade curricular do contexto acadêmico
      E não existem materiais publicados associados à disciplina "Física I"
      Quando o estudante seleciona a disciplina "Física I"
      Então nenhum material é apresentado
      E o aplicativo informa que não existem materiais disponíveis para essa disciplina

    Cenário: Acessar a organização quando não existem disciplinas disponíveis
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E não existem disciplinas cadastradas na grade curricular do contexto acadêmico
      Quando o estudante acessa a organização de materiais por disciplina
      Então nenhuma disciplina é apresentada para consulta
      E o aplicativo informa que não existem disciplinas disponíveis para a organização dos materiais

  Regra: Os materiais e as disciplinas devem respeitar o Centro Acadêmico ativo

    Cenário: Não misturar materiais de diferentes Centros Acadêmicos
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E existe o material publicado "Resumo de Cálculo I" associado à disciplina "Cálculo I" nesse CA
      E existe o material publicado "Exercícios de Cálculo I" associado à disciplina "Cálculo I" no "CA de Matemática"
      Quando o estudante consulta os materiais da disciplina "Cálculo I"
      Então o material "Resumo de Cálculo I" é apresentado
      E o material "Exercícios de Cálculo I" não é apresentado

    Cenário: Atualizar a organização ao trocar o Centro Acadêmico ativo
      Dado que o estudante está no "CA de Computação"
      E existe o material publicado "Resumo de Cálculo I" associado à disciplina "Cálculo I" nesse CA
      E existe o material publicado "Exercícios de Cálculo I" associado à disciplina "Cálculo I" no "CA de Matemática"
      Quando o estudante altera o CA ativo para "CA de Matemática"
      E consulta os materiais da disciplina "Cálculo I"
      Então o material "Exercícios de Cálculo I" é apresentado
      E o material "Resumo de Cálculo I" não é apresentado
      E a organização corresponde ao contexto do "CA de Matemática"

  Regra: Alterar a organização de materiais exige autorização no CA correspondente

    Cenário: Integrante sem permissão não altera a disciplina de um material
      Dado que o CA ativo para consulta de materiais é "CA de Computação"
      E existe o material publicado "Resumo de Cálculo I" associado à disciplina "Cálculo I"
      E a disciplina "Álgebra Linear" pertence à grade curricular do contexto acadêmico
      E o integrante pode alterar a disciplina somente em outro CA
      Quando esse integrante tenta associar "Resumo de Cálculo I" à disciplina "Álgebra Linear" sem permissão
      Então a alteração é recusada por falta de permissão
      E o material "Resumo de Cálculo I" aparece na disciplina "Cálculo I"
      E o material "Resumo de Cálculo I" fica ausente na disciplina "Álgebra Linear"
