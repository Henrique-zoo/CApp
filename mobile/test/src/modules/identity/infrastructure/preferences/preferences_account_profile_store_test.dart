/// Cache do perfil interno preserva proprietário e separação entre contas.
library;

import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:capp/src/modules/identity/identity.dart';
import 'package:capp/src/modules/identity/infrastructure/preferences/preferences_account_profile_store.dart';

import '../../../../../support/account_identity_fakes.dart';
import '../../../../../support/preferences_fake.dart';

void main() {
  test(
    'esquecer a conta remove seu CA ativo e preserva a outra conta',
    () async {
      final preferences = FakePreferences();
      addTearDown(preferences.dispose);
      final store = PreferencesAccountProfileStore(preferences);
      final value = (
        institutionId: testFavoriteAcademicCenterId,
        center: (
          id: testFavoriteAcademicCenterId,
          name: 'CA de teste',
          acronym: null as String?,
          representsCourse: false,
          courses: const <String>[],
          permissions: const <String>{},
        ),
      );

      await store.saveAcademicCenter('a', value);
      await store.saveAcademicCenter('b', value);
      await store.removeUser('a');

      expect(await store.loadAcademicCenter('a'), isNull);
      expect(await store.loadAcademicCenter('b'), value);
    },
  );

  test(
    'preserva complementos declarados, inclusive após restaurar o cache',
    () async {
      final preferences = FakePreferences();

      addTearDown(preferences.dispose);

      final store = PreferencesAccountProfileStore(preferences);
      final base = testInternalUser();

      await store.saveUser(
        'a',
        InternalUser(
          id: base.id,
          status: base.status,
          nickname: base.nickname,
          email: base.email,
          currentSemester: base.currentSemester,
          institutionEntrySemester: base.institutionEntrySemester,
          name: 'Nome declarado',
        ),
      );

      final restored = (await store.loadUser('a'))!;

      expect(restored.name, 'Nome declarado');
    },
  );

  test('rejeita perfil ativo corrompido ao reconstituir o cache', () async {
    final preferences = FakePreferences();

    addTearDown(preferences.dispose);

    final store = PreferencesAccountProfileStore(preferences);

    await store.saveUser('a', testInternalUser());

    final data = jsonDecode(
      preferences.values['capp.identity.user.a'] as String,
    ) as Map<String, dynamic>;

    data['nickname'] = '   ';
    preferences.values['capp.identity.user.a'] = jsonEncode(data);

    await expectLater(store.loadUser('a'), throwsFormatException);
  });

  test('persiste sem credenciais e remove somente o UID escolhido', () async {
    final preferences = FakePreferences();

    addTearDown(preferences.dispose);

    final store = PreferencesAccountProfileStore(preferences);

    await store.saveUser('a', testInternalUser());
    await store.saveUser('b', testInternalUser(complete: false));

    expect((await store.loadUser('a'))!.institutionEntrySemester, '2023.2');
    expect((await store.loadUser('b'))!.nickname, isNull);

    final a = preferences.values['capp.identity.user.a'] as String;

    preferences.values['capp.identity.user.b'] = a;

    await expectLater(store.loadUser('b'), throwsFormatException);
    await store.removeUser('a');

    expect(await store.loadUser('a'), isNull);
    expect(preferences.values.containsKey('capp.identity.user.b'), isTrue);
    expect(a, isNot(contains('password')));
    expect(a, isNot(contains('token')));
  });
  test(
    'descarta curso declarado de caches antigos ao persistir novamente',
    () async {
      final preferences = FakePreferences();
      addTearDown(preferences.dispose);
      final store = PreferencesAccountProfileStore(preferences);

      await store.saveUser('a', testInternalUser());
      final old = jsonDecode(
        preferences.values['capp.identity.user.a'] as String,
      ) as Map<String, dynamic>;
      old['courseName'] = 'Curso declarado';
      old['institutionalEmail'] = 'graph@example.test';
      preferences.values['capp.identity.user.a'] = jsonEncode(old);

      final user = (await store.loadUser('a'))!;
      await store.saveUser('a', user);

      expect(
        jsonDecode(preferences.values['capp.identity.user.a'] as String),
        allOf(
          isNot(contains('courseName')),
          isNot(contains('institutionalEmail')),
        ),
      );
    },
  );
}
