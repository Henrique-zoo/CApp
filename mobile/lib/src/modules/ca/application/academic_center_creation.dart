/// Contrato do cadastro de um Centro Acadêmico e da sua primeira gestão.
///
/// O formulário recebe identificadores do catálogo e envia a composição
/// completa em uma operação. O servidor verifica o vínculo, os cursos e os
/// cargos antes de gravar o CA e o primeiro mandato.
library;

import 'package:uuid/uuid.dart';

/// Curso ofertado pela instituição, com nome apropriado para exibição.
typedef CourseOption = ({UuidValue id, String name});

/// Cargo padrão e indicação de que precisa de pelo menos um integrante.
typedef RoleTemplate = ({UuidValue id, String name, bool required});

/// Código aceito pelo servidor e descrição da permissão para o formulário.
typedef RolePermission = ({String id, String label});

/// Conta pesquisável para composição da gestão, identificada pelo apelido.
typedef InitialMember = ({UuidValue id, String nickname});

/// Opções atuais do formulário para a instituição da conta autenticada.
typedef AcademicCenterCreationOptions = ({
  List<CourseOption> courses,
  List<RoleTemplate> roleTemplates,
  List<RolePermission> permissions,
});

/// Cargo atribuído a um ou mais integrantes da gestão inicial.
///
/// Um modelo padrão traz permissões determinadas pelo servidor. Um cargo
/// personalizado identifica a função pelo nome e declara suas permissões.
sealed class InitialRole {
  const InitialRole(this.members);

  /// Integrantes que receberão este cargo após a criação do CA.
  final List<InitialMember> members;

  /// Limite de ocupantes ativos deste cargo em uma gestão.
  int get maxMembers;
}

/// Atribuição de um cargo padrão, como Presidente.
final class TemplateRole extends InitialRole {
  const TemplateRole(this.template, super.members);

  final RoleTemplate template;

  @override
  int get maxMembers => 1;
}

/// Definição de um cargo local e atribuição aos seus integrantes.
final class CustomRole extends InitialRole {
  const CustomRole(this.name, this.permissions, this.maxMembers, super.members);

  final String name;
  final Set<RolePermission> permissions;
  @override
  final int maxMembers;
}

/// Dados que o servidor valida e registra juntos ao criar o CA.
typedef AcademicCenterDraft = ({
  String name,
  String? acronym,
  String description,
  List<UuidValue> courseIds,
  List<InitialRole> initialManagement,
  String? managementName,

  /// Datas civis do primeiro mandato no formato AAAA-MM-DD.
  String mandateStartDate,
  String mandateEndDate,
});

/// Operações necessárias para preencher e enviar o formulário de criação.
abstract interface class AcademicCenterCreationGateway {
  /// Carrega cursos, modelos de cargo e permissões disponíveis.
  Future<AcademicCenterCreationOptions> options();

  /// Busca contas ativas do CApp pelo apelido público.
  Future<List<InitialMember>> findMembers(String search);

  /// Registra o CA, sua primeira gestão e o mandato, retornando o UUID do CA.
  Future<UuidValue> create(AcademicCenterDraft draft);
}

/// Mensagem pública de uma operação de criação do CA que falhou.
final class AcademicCenterCreationFailure implements Exception {
  const AcademicCenterCreationFailure(this.message);

  final String message;
}
