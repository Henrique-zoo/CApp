/// Regressões das fronteiras de importação do módulo e da composição.
///
/// Fiscaliza as relações entre bibliotecas próprias das camadas e dos módulos.
/// A composição visual usa fachadas; a raiz de dependências concentra as
/// implementações concretas. A infraestrutura compartilhada não depende de app.
/// O uso de bibliotecas externas é avaliado pela responsabilidade na revisão
/// do código, sem uma lista de pacotes permitidos neste teste.
library;

import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

/// Extrai URIs de diretivas, inclusive quando divididas em várias linhas.
Iterable<String> _directives(File source) sync* {
  final pattern = RegExp(
    r'''^\s*(?:import|export)\s+['"]([^'"]+)['"]''',
    multiLine: true,
  );
  for (final match in pattern.allMatches(source.readAsStringSync())) {
    yield match.group(1)!;
  }
}

/// Resolve bibliotecas próprias independentemente dos separadores do SO.
String _target(File source, String uri) {
  if (uri.startsWith('package:capp/')) {
    return File('lib/${uri.substring('package:capp/'.length)}').absolute.uri
        .toString();
  }
  return source.absolute.uri.resolve(uri).toString();
}

/// Identifica dependências que não pertencem às camadas do próprio projeto.
bool _isExternalDependency(String uri) =>
    uri.startsWith('dart:') ||
    (uri.startsWith('package:') && !uri.startsWith('package:capp/'));

/// Lista os arquivos autorais de uma área.
Iterable<File> _sources(String root) => Directory(root)
    .listSync(recursive: true)
    .whereType<File>()
    .where(
      (file) => file.path.endsWith('.dart') && !file.path.endsWith('.g.dart'),
    );

/// Registra os limites fiscalizáveis pelas diretivas das bibliotecas.
void main() {
  test('aplicação não depende de outras camadas ou módulos', () {
    for (final module in [
      'ca',
      'news',
      'identity',
      'elections',
      'events',
      'materials',
      'demands',
      'faq',
      'mentorship',
    ]) {
      final path = 'lib/src/modules/$module/application';
      final root = Directory(path).absolute.uri.toString();
      for (final source in _sources(path)) {
        for (final uri in _directives(source)) {
          if (_isExternalDependency(uri)) continue;
          expect(
            _target(source, uri).startsWith(root),
            isTrue,
            reason: '${source.path} depende de $uri',
          );
        }
      }
    }
  });

  test('apresentação preserva as fronteiras do módulo e dos adaptadores', () {
    final sharedPresentation = File('lib/src/presentation/presentation.dart')
        .absolute
        .uri
        .toString();
    for (final moduleName in ['identity', 'events', 'demands', 'ca', 'news']) {
      final moduleRoot = Directory('lib/src/modules/$moduleName').absolute.uri
          .toString();
      for (final source in _sources(
        'lib/src/modules/$moduleName/presentation',
      )) {
        for (final uri in _directives(source)) {
          if (_isExternalDependency(uri)) continue;
          final target = _target(source, uri);
          if (target == sharedPresentation) continue;
          expect(
            target.startsWith(moduleRoot),
            isTrue,
            reason: '${source.path} depende de $uri',
          );
          expect(
            target.contains('/infrastructure/'),
            isFalse,
            reason: '${source.path} acessa uma implementação',
          );
        }
      }
    }
  });

  test('apresentação compartilhada não depende de app ou módulos', () {
    final root = Directory('lib/src/presentation').absolute.uri.toString();
    for (final source in _sources('lib/src/presentation')) {
      for (final uri in _directives(source)) {
        if (_isExternalDependency(uri)) continue;
        expect(
          _target(source, uri).startsWith(root),
          isTrue,
          reason: '${source.path} depende de $uri',
        );
      }
    }
  });

  test('infraestrutura compartilhada não conhece app ou módulos', () {
    final root = Directory('lib/src/infrastructure').absolute.uri.toString();
    for (final source in _sources('lib/src/infrastructure')) {
      for (final uri in _directives(source)) {
        if (_isExternalDependency(uri)) continue;
        expect(
          _target(source, uri).startsWith(root),
          isTrue,
          reason: '${source.path} depende de $uri',
        );
      }
    }
  });

  test('app usa fachadas e concentra integrações na raiz de composição', () {
    final root = Directory('lib/src/app').absolute.uri.toString();
    final composition = File('lib/src/app/app_dependencies.dart').absolute.uri
        .toString();
    final presentation = File('lib/src/presentation/presentation.dart')
        .absolute
        .uri
        .toString();
    final modules = Directory('lib/src/modules').absolute.uri.toString();

    for (final source in _sources('lib/src/app')) {
      if (source.absolute.uri.toString() == composition) continue;
      for (final uri in _directives(source)) {
        if (_isExternalDependency(uri)) continue;
        final target = _target(source, uri);
        if (target.startsWith(root) || target == presentation) continue;

        final relative = target.startsWith(modules)
            ? target.substring(modules.length).split('/')
            : <String>[];
        final publicModuleApi =
            relative.length == 2 &&
            (relative[1] == '${relative[0]}.dart' ||
                relative[1] == '${relative[0]}_widgets.dart');
        expect(
          publicModuleApi,
          isTrue,
          reason: '${source.path} depende diretamente de $uri',
        );
      }
    }
  });

  test('as APIs públicas exportam apenas suas camadas correspondentes', () {
    for (final api in [
      ('lib/src/modules/ca/ca.dart', 'application/'),
      ('lib/src/modules/ca/ca_widgets.dart', 'presentation/'),
      ('lib/src/modules/news/news.dart', 'application/'),
      ('lib/src/modules/news/news_widgets.dart', 'presentation/'),
      ('lib/src/modules/identity/identity.dart', 'application/'),
      ('lib/src/modules/identity/identity_widgets.dart', 'presentation/'),
      ('lib/src/modules/elections/elections.dart', 'application/'),
      ('lib/src/modules/events/events.dart', 'application/'),
      ('lib/src/modules/events/events_widgets.dart', 'presentation/'),
      ('lib/src/modules/materials/materials.dart', 'application/'),
      ('lib/src/modules/materials/materials_widgets.dart', 'presentation/'),
      ('lib/src/modules/demands/demands.dart', 'application/'),
      ('lib/src/modules/demands/demands_widgets.dart', 'presentation/'),
      ('lib/src/modules/faq/faq.dart', 'application/'),
      ('lib/src/modules/faq/faq_widgets.dart', 'presentation/'),
      ('lib/src/modules/mentorship/mentorship.dart', 'application/'),
      ('lib/src/modules/mentorship/mentorship_widgets.dart', 'presentation/'),
    ]) {
      for (final uri in _directives(File(api.$1))) {
        expect(uri.startsWith(api.$2), isTrue, reason: '${api.$1}: $uri');
      }
    }
  });
}
