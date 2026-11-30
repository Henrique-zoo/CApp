# language: pt

@backend @mobile
Funcionalidade: Programa de apadrinhamento estudantil

  Como gestor do centro acadêmico
  Quero configurar o programa e definir manualmente padrinhos e afilhados
  Para organizar o programa de apadrinhamento

  # A regra de configuração (§ 9.4 e § 9.6) é automatizada no backend contra o
  # PostgreSQL real; a interface mobile é coberta por testes de widget e de
  # serviço até existir um backend de integração para o app. Por isso as regras
  # de configuração carregam só @pending_mobile, enquanto as de pareamento
  # manual ainda carregam @pending_backend e @pending_mobile.

  @pending_backend @pending_mobile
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

  @pending_backend @pending_mobile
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
