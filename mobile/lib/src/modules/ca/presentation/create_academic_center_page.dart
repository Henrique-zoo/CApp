/// Formulário de criação de CA oferecido no menu da conta.
///
/// O catálogo fornece os cursos e cargos padrão. A busca por apelido associa
/// contas reais à gestão. O período do primeiro mandato vem do formulário e
/// pode começar antes da data de cadastro do CA. A página encerra com o UUID
/// quando o servidor confirma a gravação.
library;

import 'package:flutter/material.dart';
import 'package:uuid/uuid.dart';

import '../application/academic_center_creation.dart';

/// Reúne os dados do CA, seus cursos e os integrantes da primeira gestão.
///
/// Os cargos começam vagos. Só a presidência precisa ser preenchida para salvar.
class CreateAcademicCenterPage extends StatefulWidget {
  const CreateAcademicCenterPage({super.key, required this.gateway});

  final AcademicCenterCreationGateway gateway;

  @override
  State<CreateAcademicCenterPage> createState() =>
      _CreateAcademicCenterPageState();
}

class _CreateAcademicCenterPageState extends State<CreateAcademicCenterPage> {
  final _form = GlobalKey<FormState>();
  final _name = TextEditingController();
  final _acronym = TextEditingController();
  final _description = TextEditingController();
  final _managementName = TextEditingController();
  final _mandateStart = TextEditingController();
  final _mandateEnd = TextEditingController();
  final _courses = <UuidValue>{};
  final _roles = <InitialRole>[];
  late Future<AcademicCenterCreationOptions> _options;
  bool _saving = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _options = _loadOptions();
  }

  Future<AcademicCenterCreationOptions> _loadOptions() async {
    final options = await widget.gateway.options();

    _roles.addAll([
      for (final template in options.roleTemplates) TemplateRole(template, []),
    ]);
    return options;
  }

  @override
  void dispose() {
    _name.dispose();
    _acronym.dispose();
    _description.dispose();
    _managementName.dispose();
    _mandateStart.dispose();
    _mandateEnd.dispose();
    super.dispose();
  }

  Future<void> _selectCourses(List<CourseOption> courses) async {
    final selected = await Navigator.of(context).push<Set<UuidValue>>(
      MaterialPageRoute(
        builder: (context) =>
            _CoursesPage(courses: courses, selected: _courses),
      ),
    );
    if (!mounted || selected == null) return;

    setState(() {
      _courses
        ..clear()
        ..addAll(selected);
    });
  }

  Future<void> _addMember(InitialRole role) async {
    if (role.members.length >= role.maxMembers) return;

    final member = await Navigator.of(context).push<InitialMember>(
      MaterialPageRoute(
        builder: (context) => MemberSearchPage(
          findMembers: widget.gateway.findMembers,
          excluded: role.members.map((member) => member.id).toSet(),
        ),
      ),
    );
    if (!mounted || member == null || role.members.length >= role.maxMembers) {
      return;
    }

    setState(() => role.members.add(member));
  }

  Future<void> _addRole(List<RolePermission> permissions) async {
    final role = await Navigator.of(context).push<CustomRole>(
      MaterialPageRoute(
        builder: (context) => CustomRolePage(permissions: permissions),
      ),
    );
    if (!mounted || role == null) return;

    setState(() => _roles.add(role));
  }

  Future<void> _save() async {
    if (_saving || !_form.currentState!.validate()) return;

    if (_courses.isEmpty) {
      setState(() => _error = 'Selecione pelo menos um curso.');
      return;
    }

    for (final role in _roles.whereType<TemplateRole>()) {
      if (role.template.required && role.members.isEmpty) {
        setState(
          () => _error = 'Adicione um integrante para ${role.template.name}.',
        );
        return;
      }
    }

    FocusScope.of(context).unfocus();
    setState(() {
      _saving = true;
      _error = null;
    });

    try {
      final acronym = _acronym.text.trim();
      final managementName = _managementName.text.trim();
      final id = await widget.gateway.create((
        name: _name.text.trim(),
        acronym: acronym.isEmpty ? null : acronym,
        description: _description.text.trim(),
        courseIds: _courses.toList(),
        initialManagement: List.of(_roles),
        managementName: managementName.isEmpty ? null : managementName,
        mandateStartDate: _mandateStart.text.trim(),
        mandateEndDate: _mandateEnd.text.trim(),
      ));
      if (mounted) Navigator.of(context).pop(id);
    } on AcademicCenterCreationFailure catch (failure) {
      if (mounted) setState(() => _error = failure.message);
    } on Exception {
      if (mounted) {
        setState(
          () => _error = 'Não foi possível criar o CA. Tente novamente.',
        );
      }
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  DateTime? _mandateDate(String? value) {
    final text = value?.trim();
    if (text == null || text.length != 10) return null;

    final date = DateTime.tryParse(text);
    if (date == null ||
        date.year < 1 ||
        !date.toIso8601String().startsWith('${text}T')) {
      return null;
    }

    return date;
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('Criar CA')),
    body: SafeArea(
      child: FutureBuilder(
        future: _options,
        builder: (context, snapshot) {
          if (snapshot.hasError) {
            final error = snapshot.error;
            return Center(
              child: Padding(
                padding: const EdgeInsets.all(24),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(
                      error is AcademicCenterCreationFailure
                          ? error.message
                          : 'Não foi possível carregar o formulário.',
                    ),
                    TextButton(
                      onPressed: () {
                        final options = _loadOptions();
                        setState(() {
                          _options = options;
                        });
                      },
                      child: const Text('Tentar novamente'),
                    ),
                  ],
                ),
              ),
            );
          }

          final options = snapshot.data;
          return options == null
              ? const Center(child: CircularProgressIndicator())
              : _buildForm(context, options);
        },
      ),
    ),
  );

  Widget _buildForm(
    BuildContext context,
    AcademicCenterCreationOptions options,
  ) {
    final theme = Theme.of(context);
    return Form(
      key: _form,
      child: ListView(
        padding: const EdgeInsets.all(20),
        children: [
          TextFormField(
            enabled: !_saving,
            controller: _name,
            textCapitalization: TextCapitalization.words,
            textInputAction: TextInputAction.next,
            maxLength: 255,
            decoration: const InputDecoration(labelText: 'Nome oficial'),
            validator: (value) =>
                value!.trim().isEmpty ? 'Informe o nome oficial.' : null,
          ),
          const SizedBox(height: 12),
          TextFormField(
            enabled: !_saving,
            controller: _acronym,
            maxLength: 30,
            textInputAction: TextInputAction.next,
            decoration: const InputDecoration(labelText: 'Sigla (opcional)'),
          ),
          const SizedBox(height: 12),
          TextFormField(
            enabled: !_saving,
            controller: _description,
            maxLength: 4000,
            minLines: 2,
            maxLines: 5,
            decoration: const InputDecoration(
              labelText: 'Descrição (opcional)',
            ),
          ),
          const SizedBox(height: 16),
          ListTile(
            contentPadding: EdgeInsets.zero,
            title: Text(
              'Cursos representados',
              style: theme.textTheme.titleMedium,
            ),
            subtitle: Text(
              options.courses.isEmpty
                  ? 'Nenhum curso disponível na sua instituição.'
                  : _courses.isEmpty
                  ? 'Selecione pelo menos um curso'
                  : [
                      for (final course in options.courses)
                        if (_courses.contains(course.id)) course.name,
                    ].join(', '),
            ),
            trailing: const Icon(Icons.chevron_right),
            onTap: _saving || options.courses.isEmpty
                ? null
                : () => _selectCourses(options.courses),
          ),
          const Divider(height: 32),
          Text('Gestão inicial', style: theme.textTheme.titleMedium),
          const SizedBox(height: 12),
          TextFormField(
            enabled: !_saving,
            controller: _managementName,
            maxLength: 120,
            textCapitalization: TextCapitalization.words,
            textInputAction: TextInputAction.next,
            decoration: const InputDecoration(
              labelText: 'Nome da gestão (opcional)',
            ),
          ),
          const SizedBox(height: 12),
          TextFormField(
            enabled: !_saving,
            controller: _mandateStart,
            keyboardType: TextInputType.datetime,
            textInputAction: TextInputAction.next,
            decoration: const InputDecoration(
              labelText: 'Início do mandato',
              hintText: 'AAAA-MM-DD',
            ),
            validator: (value) => _mandateDate(value) == null
                ? 'Informe a data no formato AAAA-MM-DD.'
                : null,
          ),
          const SizedBox(height: 12),
          TextFormField(
            enabled: !_saving,
            controller: _mandateEnd,
            keyboardType: TextInputType.datetime,
            decoration: const InputDecoration(
              labelText: 'Fim do mandato',
              hintText: 'AAAA-MM-DD',
            ),
            validator: (value) {
              final end = _mandateDate(value);
              if (end == null) return 'Informe a data no formato AAAA-MM-DD.';

              final start = _mandateDate(_mandateStart.text);
              if (start != null && !end.isAfter(start)) {
                return 'O fim do mandato deve ser posterior ao início.';
              }
              return null;
            },
          ),
          const SizedBox(height: 12),
          for (final role in _roles) ...[
            ListTile(
              contentPadding: EdgeInsets.zero,
              title: Text(switch (role) {
                TemplateRole(:final template) => template.name,
                CustomRole(:final name) => name,
              }),
              subtitle: switch (role) {
                TemplateRole(:final template) when template.required =>
                  const Text('Obrigatório'),
                CustomRole(:final maxMembers) => Text(
                  '${role.members.length} de $maxMembers vagas preenchidas',
                ),
                _ => null,
              },
              trailing: Wrap(
                children: [
                  IconButton(
                    tooltip: 'Adicionar integrante',
                    onPressed: _saving || role.members.length >= role.maxMembers
                        ? null
                        : () => _addMember(role),
                    icon: const Icon(Icons.person_add_outlined),
                  ),
                  if (role is CustomRole)
                    IconButton(
                      tooltip: 'Remover cargo',
                      onPressed: _saving
                          ? null
                          : () => setState(() => _roles.remove(role)),
                      icon: const Icon(Icons.delete_outline),
                    ),
                ],
              ),
            ),
            Wrap(
              spacing: 8,
              runSpacing: 4,
              children: [
                for (final member in role.members)
                  InputChip(
                    label: Text(member.nickname),
                    onDeleted: _saving
                        ? null
                        : () => setState(() => role.members.remove(member)),
                  ),
              ],
            ),
          ],
          Align(
            alignment: Alignment.centerLeft,
            child: TextButton.icon(
              onPressed: _saving ? null : () => _addRole(options.permissions),
              icon: const Icon(Icons.add),
              label: const Text('Criar cargo'),
            ),
          ),
          if (_error case final message?) ...[
            const SizedBox(height: 8),
            Semantics(
              liveRegion: true,
              child: Text(
                message,
                style: TextStyle(color: theme.colorScheme.error),
              ),
            ),
          ],
          const SizedBox(height: 16),
          FilledButton(
            onPressed: _saving || options.courses.isEmpty ? null : _save,
            child: Text(_saving ? 'Criando…' : 'Criar CA'),
          ),
        ],
      ),
    );
  }
}

/// Seleção múltipla que só altera o cadastro quando o usuário confirma.
class _CoursesPage extends StatefulWidget {
  const _CoursesPage({required this.courses, required this.selected});

  final List<CourseOption> courses;
  final Set<UuidValue> selected;

  @override
  State<_CoursesPage> createState() => _CoursesPageState();
}

class _CoursesPageState extends State<_CoursesPage> {
  late final _selected = {...widget.selected};
  String _query = '';

  @override
  Widget build(BuildContext context) {
    final visible = widget.courses
        .where((course) => course.name.toLowerCase().contains(_query))
        .toList();

    return Scaffold(
      appBar: AppBar(title: const Text('Cursos representados')),
      body: SafeArea(
        child: Column(
          children: [
            Padding(
              padding: const EdgeInsets.all(16),
              child: TextField(
                onChanged: (value) =>
                    setState(() => _query = value.trim().toLowerCase()),
                decoration: const InputDecoration(
                  labelText: 'Buscar curso',
                  prefixIcon: Icon(Icons.search),
                ),
              ),
            ),
            Expanded(
              child: visible.isEmpty
                  ? const Center(child: Text('Nenhum curso encontrado.'))
                  : ListView.builder(
                      itemCount: visible.length,
                      itemBuilder: (context, index) {
                        final course = visible[index];
                        return CheckboxListTile(
                          title: Text(course.name),
                          value: _selected.contains(course.id),
                          onChanged: (checked) => setState(() {
                            if (checked == true) {
                              _selected.add(course.id);
                            } else {
                              _selected.remove(course.id);
                            }
                          }),
                        );
                      },
                    ),
            ),
            Padding(
              padding: const EdgeInsets.all(16),
              child: FilledButton(
                onPressed: () => Navigator.of(context).pop(_selected),
                child: const Text('Confirmar cursos'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// Pesquisa contas pelo apelido e devolve uma seleção para o cargo atual.
class MemberSearchPage extends StatefulWidget {
  const MemberSearchPage({
    super.key,
    required this.findMembers,
    required this.excluded,
  });

  final Future<List<InitialMember>> Function(String) findMembers;
  final Set<UuidValue> excluded;

  @override
  State<MemberSearchPage> createState() => _MemberSearchPageState();
}

class _MemberSearchPageState extends State<MemberSearchPage> {
  final _search = TextEditingController();
  Future<List<InitialMember>>? _results;

  @override
  void dispose() {
    _search.dispose();
    super.dispose();
  }

  void _submit() {
    final search = _search.text.trim();
    if (search.runes.length < 2) return;

    FocusScope.of(context).unfocus();
    final results = widget.findMembers(search);
    setState(() {
      _results = results;
    });
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('Adicionar integrante')),
    body: SafeArea(
      child: Column(
        children: [
          Padding(
            padding: const EdgeInsets.all(16),
            child: TextField(
              controller: _search,
              textInputAction: TextInputAction.search,
              onSubmitted: (_) => _submit(),
              decoration: InputDecoration(
                labelText: 'Buscar por apelido',
                suffixIcon: IconButton(
                  onPressed: _submit,
                  tooltip: 'Buscar integrantes',
                  icon: const Icon(Icons.search),
                ),
              ),
            ),
          ),
          Expanded(
            child: FutureBuilder(
              future: _results,
              builder: (context, snapshot) {
                if (_results == null) {
                  return const Center(
                    child: Text('Digite pelo menos dois caracteres.'),
                  );
                }
                if (snapshot.connectionState == ConnectionState.waiting) {
                  return const Center(child: CircularProgressIndicator());
                }
                if (snapshot.hasError) {
                  final error = snapshot.error;
                  return Center(
                    child: Text(
                      error is AcademicCenterCreationFailure
                          ? error.message
                          : 'Não foi possível buscar integrantes.',
                    ),
                  );
                }
                final members = snapshot.data!
                    .where((member) => !widget.excluded.contains(member.id))
                    .toList();

                return members.isEmpty
                    ? const Center(child: Text('Nenhum integrante encontrado.'))
                    : ListView(
                        children: [
                          for (final member in members)
                            ListTile(
                              title: Text(member.nickname),
                              onTap: () => Navigator.of(context).pop(member),
                            ),
                        ],
                      );
              },
            ),
          ),
        ],
      ),
    ),
  );
}

/// Define um cargo local que será persistido na transação do CA.
class CustomRolePage extends StatefulWidget {
  const CustomRolePage({super.key, required this.permissions});

  final List<RolePermission> permissions;

  @override
  State<CustomRolePage> createState() => _CustomRolePageState();
}

class _CustomRolePageState extends State<CustomRolePage> {
  final _name = TextEditingController();
  final _capacity = TextEditingController(text: '1');
  final _permissions = <RolePermission>{};

  @override
  void dispose() {
    _name.dispose();
    _capacity.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final maxMembers = int.tryParse(_capacity.text.trim());
    final validCapacity =
        maxMembers != null && maxMembers >= 1 && maxMembers <= 2147483647;
    return Scaffold(
      appBar: AppBar(title: const Text('Criar cargo')),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.all(20),
          children: [
            TextField(
              controller: _name,
              maxLength: 120,
              onChanged: (_) => setState(() {}),
              decoration: const InputDecoration(labelText: 'Nome do cargo'),
            ),
            const SizedBox(height: 16),
            TextField(
              controller: _capacity,
              keyboardType: TextInputType.number,
              onChanged: (_) => setState(() {}),
              decoration: InputDecoration(
                labelText: 'Limite de integrantes',
                errorText: validCapacity
                    ? null
                    : 'Informe um número inteiro positivo válido.',
              ),
            ),
            const SizedBox(height: 16),
            Text('Permissões', style: Theme.of(context).textTheme.titleMedium),
            for (final permission in widget.permissions)
              CheckboxListTile(
                title: Text(permission.label),
                contentPadding: EdgeInsets.zero,
                value: _permissions.contains(permission),
                onChanged: (checked) => setState(() {
                  if (checked == true) {
                    _permissions.add(permission);
                  } else {
                    _permissions.remove(permission);
                  }
                }),
              ),
            FilledButton(
              onPressed: _name.text.trim().isEmpty || !validCapacity
                  ? null
                  : () => Navigator.of(context).pop(
                      CustomRole(
                        _name.text.trim(),
                        _permissions,
                        maxMembers,
                        [],
                      ),
                    ),
              child: const Text('Adicionar cargo'),
            ),
          ],
        ),
      ),
    );
  }
}
