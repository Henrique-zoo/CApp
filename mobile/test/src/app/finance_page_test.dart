import 'dart:typed_data';

import 'package:capp/src/app/finance_page.dart';
import 'package:capp/src/modules/materials/materials.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

class _Files implements MaterialDevice {
  final document = Uint8List.fromList([37, 80, 68, 70]);
  Uint8List? saved;

  @override
  Future<PdfSelection?> choosePdf() async =>
      (name: 'nota.pdf', bytes: document);

  @override
  Future<bool> savePdf(String name, Uint8List bytes) async {
    saved = bytes;
    return true;
  }

  @override
  Future<bool> openLink(Uri uri) async => false;
}

void main() {
  testWidgets('publica em centavos, recarrega o mural e salva o PDF', (
    tester,
  ) async {
    final files = _Files();
    final entries = <FinancialRecord>[];
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: FinancePage(
            list: () async => List.of(entries),
            download: (_) async => files.document,
            files: files,
            publish: (entry, pdf) async {
              expect(pdf.name, 'nota.pdf');
              entries.add(entry);
            },
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.text('Nenhum lançamento publicado neste CA.'), findsOneWidget);
    await tester.tap(find.text('Publicar lançamento'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.widgetWithText(TextField, 'Descrição'),
      'Compra de papel',
    );
    await tester.enterText(
      find.widgetWithText(TextField, 'Valor em reais'),
      '350,50',
    );
    await tester.tap(find.text('Selecionar comprovante PDF'));
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilledButton, 'Publicar'));
    await tester.pumpAndSettle();
    expect(entries.single.amountCents, 35050);
    expect(find.text('Compra de papel'), findsOneWidget);
    await tester.tap(find.byTooltip('Salvar comprovante'));
    await tester.pumpAndSettle();
    expect(files.saved, files.document);
  });
}
