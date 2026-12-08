part of 'institutional_affiliation.dart';

/// Vínculo estudantil confirmado pelo backend.
///
/// Esta variante descreve o protocolo HTTP e é convertida para o modelo da
/// aplicação pelo mapper do gateway. O cache possui representação própria.
/// Carrega o nome do Graph e, quando disponível, o nome de exibição do catálogo.
/// Construir o DTO não comprova validade atual ou autorização.
final class StudentAffiliation extends InstitutionalAffiliation {
  /// Cria o vínculo confirmado com curso não vazio fornecido pelo Graph.
  ///
  /// [courseName] é preservado sem aparar; nulo não faz parte do tipo e vazio ou
  /// somente espaços lança [FormatException]. A instância descreve o protocolo,
  /// não prova que a confirmação continua vigente ou autoriza uma operação.
  StudentAffiliation({required this.courseName, this.courseDisplayName}) {
    if (courseName.trim().isEmpty) {
      throw const FormatException(
        'Vínculo estudantil exige curso institucional',
      );
    }
  }

  /// Curso não vazio informado em `jobTitle`.
  final String courseName;

  /// Nome de exibição no catálogo da instituição, quando enviado pelo backend.
  final String? courseDisplayName;

  /// Desserializa um vínculo `student` com a propriedade `courseName` presente.
  ///
  /// Lança [FormatException] se o tipo estiver incorreto, se o campo estiver
  /// ausente, nulo, vazio ou composto apenas por espaços.
  /// Outras chaves são aceitas; nenhum texto é aparado ou normalizado.
  factory StudentAffiliation.fromJson(Map<String, dynamic> json) {
    if (json['type'] != 'student' || !json.containsKey('courseName')) {
      throw const FormatException('Vínculo estudantil inválido');
    }
    final raw = json['courseName'];
    if (raw is! String) {
      throw const FormatException('courseName deve ser uma string não vazia');
    }

    final displayName = json['courseDisplayName'];
    if (displayName != null && displayName is! String) {
      throw const FormatException('courseDisplayName deve ser uma string');
    }

    return StudentAffiliation(
      courseName: raw,
      courseDisplayName: displayName as String?,
    );
  }

  /// Serializa `type: student`, o curso do Graph e o nome de exibição, se presente.
  @override
  Map<String, dynamic> toJson() => {
    'type': 'student',
    'courseName': courseName,
    'courseDisplayName': ?courseDisplayName,
  };
}
