/// Campos para informar o período do mandato na criação do CA e na sucessão.
///
/// A digitação segue o padrão brasileiro. A validação produz datas civis, que
/// os formulários convertem para o formato ISO usado no envio ao servidor.
library;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

final _mandateDatePattern = RegExp(r'^([0-9]{2})/([0-9]{2})/([0-9]{4})$');

/// Lê uma data civil no formato `dd/mm/aaaa`.
///
/// Retorna `null` se o texto estiver incompleto ou a data não existir,
/// como `31/02/2026`.
DateTime? parseMandateDate(String? text) {
  final match = _mandateDatePattern.firstMatch(text ?? '');
  if (match == null) return null;

  final day = int.parse(match[1]!);
  final month = int.parse(match[2]!);
  final year = int.parse(match[3]!);
  if (year == 0) return null;

  final date = DateTime(year, month, day);
  return date.year == year && date.month == month && date.day == day
      ? date
      : null;
}

/// Lê as duas datas para o envio, mesmo quando os campos estão fora da tela.
///
/// Retorna `null` se alguma data for inválida ou se o fim não vier depois do
/// início.
({DateTime start, DateTime end})? parseMandatePeriod(
  String startText,
  String endText,
) {
  final start = parseMandateDate(startText);
  final end = parseMandateDate(endText);
  if (start == null || end == null || !end.isAfter(start)) return null;

  return (start: start, end: end);
}

/// Lê e valida os dois limites do mandato no [Form] que contém estes campos.
///
/// Os controladores preservam a digitação até o envio. Quando [showCalendar]
/// está habilitado, o usuário também pode escolher as datas no calendário.
class MandateDateFields extends StatelessWidget {
  const MandateDateFields({
    super.key,
    required this.start,
    required this.end,
    this.enabled = true,
    this.showCalendar = false,
  });

  final TextEditingController start;
  final TextEditingController end;
  final bool enabled;
  final bool showCalendar;

  Future<void> _selectDate(
    BuildContext context,
    TextEditingController controller,
  ) async {
    final today = DateTime.now();
    final firstDate = DateTime(today.year - 10);
    final lastDate = DateTime(today.year + 10);
    final current = parseMandateDate(controller.text);
    final inRange =
        current != null &&
        !current.isBefore(firstDate) &&
        !current.isAfter(lastDate);

    final date = await showDatePicker(
      context: context,
      initialDate: inRange ? current : today,
      firstDate: firstDate,
      lastDate: lastDate,
      initialEntryMode: DatePickerEntryMode.calendarOnly,
    );
    if (context.mounted && date != null) {
      controller.text = MaterialLocalizations.of(context)
          .formatCompactDate(date);
    }
  }

  Widget _field(
    BuildContext context, {
    required TextEditingController controller,
    required String label,
    required bool isStart,
  }) => TextFormField(
    enabled: enabled,
    controller: controller,
    keyboardType: TextInputType.number,
    textInputAction: isStart ? TextInputAction.next : TextInputAction.done,
    inputFormatters: const [_MandateDateFormatter()],
    decoration: InputDecoration(
      labelText: label,
      hintText: 'DD/MM/AAAA',
      suffixIcon: showCalendar
          ? IconButton(
              tooltip: 'Selecionar data no calendário',
              onPressed: enabled
                  ? () => _selectDate(context, controller)
                  : null,
              icon: const Icon(Icons.calendar_today_outlined),
            )
          : null,
    ),
    validator: (value) {
      final date = parseMandateDate(value);
      if (date == null) return 'Informe uma data válida no formato DD/MM/AAAA.';

      final startDate = isStart ? null : parseMandateDate(start.text);
      if (startDate != null && !date.isAfter(startDate)) {
        return 'O fim do mandato deve ser posterior ao início.';
      }

      return null;
    },
  );

  @override
  Widget build(BuildContext context) => Column(
    children: [
      _field(
        context,
        controller: start,
        label: 'Início do mandato',
        isStart: true,
      ),
      const SizedBox(height: 12),
      _field(context, controller: end, label: 'Fim do mandato', isStart: false),
    ],
  );
}

/// Insere as barras ao digitar ou colar até oito dígitos.
///
/// Conserva a posição da seleção em relação aos dígitos ao editar no meio.
class _MandateDateFormatter extends TextInputFormatter {
  const _MandateDateFormatter();

  static final _digit = RegExp(r'[0-9]');

  @override
  TextEditingValue formatEditUpdate(
    TextEditingValue oldValue,
    TextEditingValue newValue,
  ) {
    if (!newValue.composing.isCollapsed) return newValue;

    final digits = [
      for (final match in _digit.allMatches(newValue.text).take(8)) match[0]!,
    ];
    final formatted = StringBuffer();
    for (var index = 0; index < digits.length; index++) {
      if (index == 2 || index == 4) formatted.write('/');
      formatted.write(digits[index]);
    }

    int offset(int inputOffset) {
      final count = _digit
          .allMatches(newValue.text.substring(0, inputOffset))
          .take(8)
          .length;
      return count + (count > 2 ? 1 : 0) + (count > 4 ? 1 : 0);
    }

    return TextEditingValue(
      text: formatted.toString(),
      selection: newValue.selection.isValid
          ? newValue.selection.copyWith(
              baseOffset: offset(newValue.selection.baseOffset),
              extentOffset: offset(newValue.selection.extentOffset),
            )
          : TextSelection.collapsed(offset: formatted.length),
    );
  }
}
