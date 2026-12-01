# language: pt

@backend @mobile
Funcionalidade: Programa de apadrinhamento estudantil

  Como gestor do centro acadêmico
  Quero configurar o programa e definir manualmente padrinhos e afilhados
  Para organizar o programa de apadrinhamento

  # As regras de configuração (§ 9.4 e § 9.6), de inscrição (§ 9.1) e de
  # pareamento manual (§ 9.2) são automatizadas no backend contra o PostgreSQL
  # real; a interface mobile é coberta por testes de widget e de serviço até
  # existir um backend de integração para o app. Por isso todas as regras
  # carregam @isolated_database, porque gravam no banco, e @pending_mobile.

  @isolated_database @pending_mobile
  Regra: O pareamento manual utiliza participantes válidos do programa

    Cenário: Gestor associa um afilhado a um padrinho
      Dado que o programa de apadrinhamento está configurado
      E existem participantes com inscrição válida no programa
      E o gestor possui a permissão "Gerenciar o apadrinhamento" no CA do programa
      Quando ele seleciona um participante como padrinho
      E associa outro participante como afilhado
      Então a associação entre os dois participantes é registrada
      E o pareamento fica disponível na organização do programa

    Cenário: Gestor tenta associar um participante não inscrito
      Dado que o programa de apadrinhamento está configurado
      E o gestor possui a permissão "Gerenciar o apadrinhamento" no CA do programa
      E existe uma pessoa que não está inscrita no programa
      Quando ele tenta selecionar essa pessoa como padrinho ou afilhado
      Então a seleção é recusada
      E nenhum pareamento é registrado com essa pessoa

    Cenário: Gestor tenta confirmar um pareamento incompleto
      Dado que o programa de apadrinhamento está configurado
      E o gestor possui a permissão "Gerenciar o apadrinhamento" no CA do programa
      Quando ele tenta confirmar o pareamento sem selecionar um padrinho ou um afilhado
      Então o pareamento não é registrado
      E o gestor é informado de que precisa selecionar os dois participantes

  @isolated_database @pending_mobile
  Regra: O pareamento manual exige a permissão correspondente no CA do programa

    Cenário: Integrante sem a permissão não registra pareamentos
      Dado que o programa de apadrinhamento está configurado
      E existem participantes com inscrição válida no programa
      E o integrante da gestão não possui a permissão "Gerenciar o apadrinhamento" nesse CA
      Quando tenta confirmar um pareamento manual
      Então a operação é recusada por falta de permissão
      E nenhum pareamento é registrado

    Cenário: A permissão em outro CA não autoriza o pareamento neste programa
      Dado que o programa de apadrinhamento está configurado
      E o integrante possui a permissão "Gerenciar o apadrinhamento" somente em outro CA
      Quando tenta confirmar um pareamento manual neste programa
      Então a operação é recusada por falta de permissão
      E os pareamentos do programa permanecem inalterados

  @isolated_database @pending_mobile
  Regra: A configuração define a estratégia, os padrinhos por calouro e o alcance entre cursos

    Cenário: Gestor mantém a estratégia de pareamento manual
      Dado que o programa de apadrinhamento está configurado
      E o gestor possui a permissão "Gerenciar o apadrinhamento" no CA do programa
      Quando ele define a estratégia ativa como "manual"
      Então a configuração do programa registra a estratégia "manual"

    Esquema do Cenário: Estratégia ainda não disponível é recusada
      Dado que o programa de apadrinhamento está configurado
      E o gestor possui a permissão "Gerenciar o apadrinhamento" no CA do programa
      Quando ele define a estratégia ativa como "<estrategia>"
      Então a configuração é recusada porque a estratégia ainda não está disponível
      E a configuração do programa permanece inalterada

      Exemplos:
        | estrategia |
        | criteria   |
        | secrets    |
        | neural     |

    Esquema do Cenário: Gestor define o número de padrinhos por calouro
      Dado que o programa de apadrinhamento está configurado
      E o gestor possui a permissão "Gerenciar o apadrinhamento" no CA do programa
      Quando ele define o máximo de padrinhos por calouro como <padrinhos>
      Então a configuração do programa registra o máximo de padrinhos por calouro como <padrinhos>

      Exemplos:
        | padrinhos |
        | 1         |
        | 3         |
        | 10        |

    Esquema do Cenário: Número de padrinhos por calouro inválido é recusado
      Dado que o programa de apadrinhamento está configurado
      E o gestor possui a permissão "Gerenciar o apadrinhamento" no CA do programa
      Quando ele define o máximo de padrinhos por calouro como <padrinhos>
      Então a configuração é recusada por ser inválida
      E a configuração do programa permanece inalterada

      Exemplos:
        | padrinhos |
        | 0         |
        | -1        |

    Cenário: Gestor reduz os padrinhos por calouro sem encerrar vínculos existentes
      Dado que o programa de apadrinhamento está configurado
      E o gestor possui a permissão "Gerenciar o apadrinhamento" no CA do programa
      Quando ele define o máximo de padrinhos por calouro como 1
      Então a configuração do programa registra o máximo de padrinhos por calouro como 1
      E o gestor é informado de que os participantes e vínculos existentes não são alterados

    Cenário: Gestor aceita veteranos de outros cursos
      Dado que o programa de apadrinhamento está configurado
      E o gestor possui a permissão "Gerenciar o apadrinhamento" no CA do programa
      Quando ele define que o programa aceita veteranos de outros cursos
      Então a configuração do programa registra que aceita veteranos de outros cursos
      E um veterano de outro curso pode se inscrever como padrinho

    Cenário: Gestor restringe o programa aos cursos representados pelo CA
      Dado que o programa de apadrinhamento está configurado
      E o gestor possui a permissão "Gerenciar o apadrinhamento" no CA do programa
      Quando ele define que o programa só aceita veteranos dos cursos representados pelo CA
      Então a configuração do programa registra que aceita apenas veteranos dos cursos representados
      E um veterano de outro curso não pode se inscrever como padrinho
      E um veterano de um curso representado pelo CA pode se inscrever como padrinho
      E o gestor é informado de que os participantes e vínculos existentes não são alterados

  @isolated_database @pending_mobile
  Regra: A configuração do programa exige a permissão correspondente no CA do programa

    Cenário: Integrante sem a permissão não altera a configuração
      Dado que o programa de apadrinhamento está configurado
      E o integrante da gestão não possui a permissão "Gerenciar o apadrinhamento" nesse CA
      Quando tenta alterar a configuração do programa
      Então a alteração é recusada por falta de permissão no CA do programa
      E a configuração do programa permanece inalterada

    Cenário: A permissão em outro CA não autoriza alterar a configuração deste programa
      Dado que o programa de apadrinhamento está configurado
      E o integrante possui a permissão "Gerenciar o apadrinhamento" somente em outro CA
      Quando tenta alterar a configuração do programa
      Então a alteração é recusada por falta de permissão no CA do programa
      E a configuração do programa permanece inalterada

    Cenário: Integrante sem a permissão não consulta a configuração
      Dado que o programa de apadrinhamento está configurado
      E o integrante da gestão não possui a permissão "Gerenciar o apadrinhamento" nesse CA
      Quando tenta consultar a configuração do programa
      Então a consulta é recusada por falta de permissão no CA do programa

  # A inscrição (§ 9.1) é automatizada no backend contra o PostgreSQL real; a
  # interface mobile é coberta por testes de widget e de serviço até existir um
  # backend de integração para o app, por isso a regra carrega @pending_mobile.
  # A verificação estudantil vale para calouro e veterano; a restrição de curso
  # do § 9.6 vale só para o veterano. O papel é declarado pela própria pessoa e
  # não pode ser corrigido depois: a saída não devolve a vaga no programa.
  @isolated_database @pending_mobile
  Regra: A inscrição identifica o papel e valida a elegibilidade

    Cenário: Estudante verificado se inscreve como calouro
      Dado que o programa de apadrinhamento está configurado
      E que o programa está aberto para inscrições
      E existe uma pessoa com verificação estudantil válida no curso "Medicina"
      Quando essa pessoa se inscreve como "calouro"
      Então a inscrição é registrada como ativa com o papel "calouro"
      E o vínculo acadêmico da pessoa é registrado no curso "Medicina"

    Cenário: Veterano de um curso representado pelo CA se inscreve como padrinho
      Dado que o programa de apadrinhamento está configurado
      E que o CA representa o curso "Ciência da Computação"
      E que o programa aceita apenas veteranos dos cursos representados pelo CA
      E que o programa está aberto para inscrições
      E existe uma pessoa com verificação estudantil válida no curso "Ciência da Computação"
      Quando essa pessoa se inscreve como "veterano"
      Então a inscrição é registrada como ativa com o papel "veterano"
      E o vínculo acadêmico da pessoa é registrado no curso "Ciência da Computação"

    Cenário: Veterano de outro curso não se inscreve quando o programa é restrito aos cursos do CA
      Dado que o programa de apadrinhamento está configurado
      E que o CA representa o curso "Ciência da Computação"
      E que o programa aceita apenas veteranos dos cursos representados pelo CA
      E que o programa está aberto para inscrições
      E existe uma pessoa com verificação estudantil válida no curso "Medicina"
      Quando essa pessoa se inscreve como "veterano"
      Então a inscrição é recusada porque o curso da pessoa não é aceito no programa
      E nenhuma inscrição da pessoa é registrada

    Cenário: Veterano de outro curso se inscreve quando o programa aceita outros cursos
      Dado que o programa de apadrinhamento está configurado
      E que o CA representa o curso "Ciência da Computação"
      E que o programa aceita veteranos de outros cursos
      E que o programa está aberto para inscrições
      E existe uma pessoa com verificação estudantil válida no curso "Medicina"
      Quando essa pessoa se inscreve como "veterano"
      Então a inscrição é registrada como ativa com o papel "veterano"
      E o vínculo acadêmico da pessoa é registrado no curso "Medicina"

    Cenário: Calouro de qualquer curso se inscreve mesmo quando o programa é restrito aos cursos do CA
      Dado que o programa de apadrinhamento está configurado
      E que o CA representa o curso "Ciência da Computação"
      E que o programa aceita apenas veteranos dos cursos representados pelo CA
      E que o programa está aberto para inscrições
      E existe uma pessoa com verificação estudantil válida no curso "Medicina"
      Quando essa pessoa se inscreve como "calouro"
      Então a inscrição é registrada como ativa com o papel "calouro"

    Esquema do Cenário: Pessoa sem verificação estudantil válida não se inscreve
      Dado que o programa de apadrinhamento está configurado
      E que o programa está aberto para inscrições
      E existe uma pessoa sem verificação estudantil válida
      Quando essa pessoa se inscreve como "<papel>"
      Então a inscrição é recusada porque a pessoa não tem verificação estudantil válida
      E nenhuma inscrição da pessoa é registrada

      Exemplos:
        | papel    |
        | calouro  |
        | veterano |

    Esquema do Cenário: Programa que não está aberto não recebe inscrições
      Dado que o programa de apadrinhamento está configurado
      E que o programa está <situacao>
      E existe uma pessoa com verificação estudantil válida no curso "Medicina"
      Quando essa pessoa se inscreve como "calouro"
      Então a inscrição é recusada porque o programa não está aceitando inscrições
      E nenhuma inscrição da pessoa é registrada

      Exemplos:
        | situacao    |
        | em rascunho |
        | encerrado   |

    Cenário: Inscrição duplicada no mesmo programa é recusada
      Dado que o programa de apadrinhamento está configurado
      E que o programa está aberto para inscrições
      E existe uma pessoa com verificação estudantil válida no curso "Medicina"
      E essa pessoa está inscrita como "calouro"
      Quando essa pessoa se inscreve como "veterano"
      Então a inscrição é recusada porque a pessoa já está inscrita
      E continua existindo uma única inscrição da pessoa no programa

    Cenário: Participante sai do programa e a inscrição permanece como histórico
      Dado que o programa de apadrinhamento está configurado
      E que o programa está aberto para inscrições
      E existe uma pessoa com verificação estudantil válida no curso "Medicina"
      E essa pessoa está inscrita como "calouro"
      Quando essa pessoa sai do programa
      Então a inscrição da pessoa fica inativa e permanece no histórico
      E a pessoa não consegue se inscrever novamente neste programa

    Cenário: Estudante verificado consulta os programas abertos do CA
      Dado que o programa de apadrinhamento está configurado
      E que o programa está aberto para inscrições
      E existe uma pessoa com verificação estudantil válida no curso "Medicina"
      Quando essa pessoa consulta os programas abertos do CA
      Então o programa aparece entre os programas abertos da pessoa

    Cenário: Pessoa sem verificação estudantil não consulta os programas abertos
      Dado que o programa de apadrinhamento está configurado
      E que o programa está aberto para inscrições
      E existe uma pessoa sem verificação estudantil válida
      Quando essa pessoa consulta os programas abertos do CA
      Então a consulta é recusada porque a pessoa não tem verificação estudantil válida

    Cenário: Gestor lista os participantes com o curso de cada um
      Dado que o programa de apadrinhamento está configurado
      E que o programa está aberto para inscrições
      E existem um calouro e um veterano inscritos no programa
      E o gestor possui a permissão "Gerenciar o apadrinhamento" no CA do programa
      Quando ele lista os participantes do programa
      Então a lista traz o calouro e o veterano com o curso de cada um

    Esquema do Cenário: Gestor filtra a lista de participantes por papel
      Dado que o programa de apadrinhamento está configurado
      E que o programa está aberto para inscrições
      E existem um calouro e um veterano inscritos no programa
      E o gestor possui a permissão "Gerenciar o apadrinhamento" no CA do programa
      Quando ele lista os participantes do programa com o papel "<papel>"
      Então a lista traz somente participantes com o papel "<papel>"

      Exemplos:
        | papel    |
        | calouro  |
        | veterano |

    Cenário: Gestor retira um participante e a inscrição permanece como histórico
      Dado que o programa de apadrinhamento está configurado
      E que o programa está aberto para inscrições
      E existem um calouro e um veterano inscritos no programa
      E o gestor possui a permissão "Gerenciar o apadrinhamento" no CA do programa
      Quando ele retira o veterano do programa
      Então a inscrição do veterano fica inativa e permanece no histórico
      E a inscrição do calouro continua ativa

    Cenário: Integrante sem a permissão não lista nem retira participantes
      Dado que o programa de apadrinhamento está configurado
      E que o programa está aberto para inscrições
      E existem um calouro e um veterano inscritos no programa
      E o integrante da gestão não possui a permissão "Gerenciar o apadrinhamento" nesse CA
      Quando tenta listar os participantes do programa
      E tenta retirar um participante do programa
      Então a listagem é recusada por falta de permissão no CA do programa
      E a retirada é recusada por falta de permissão no CA do programa
      E as duas inscrições continuam ativas

    Cenário: A permissão em outro CA não autoriza listar nem retirar participantes deste programa
      Dado que o programa de apadrinhamento está configurado
      E que o programa está aberto para inscrições
      E existem um calouro e um veterano inscritos no programa
      E o integrante possui a permissão "Gerenciar o apadrinhamento" somente em outro CA
      Quando tenta listar os participantes do programa
      E tenta retirar um participante do programa
      Então a listagem é recusada por falta de permissão no CA do programa
      E a retirada é recusada por falta de permissão no CA do programa
      E as duas inscrições continuam ativas
