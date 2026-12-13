import 'dart:typed_data';

import 'package:capp/src/app/finance_page.dart';
import 'package:capp/src/infrastructure/backend/finance/finance_api.dart';
import 'package:capp/src/modules/materials/materials.dart';
import 'package:capp/src/modules/materials/infrastructure/material_device.dart';
import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart' show MethodCall, MethodChannel;
import 'package:flutter_test/flutter_test.dart';

import '../../support/http_fakes.dart';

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
    final api = FinanceApi(
      createTestDio(
        FakeHttpAdapter((request) {
          expect(
            request.path,
            '/academic-centers/ca/financial-entries/${entries.single.id}/document',
          );
          expect(request.extra['firebaseAuth'], isTrue);
          expect(request.extra['firebaseAppCheck'], isTrue);
          return ResponseBody.fromBytes(
            files.document,
            200,
            headers: {
              Headers.contentTypeHeader: ['application/pdf'],
            },
          );
        }),
      ),
    );
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: FinancePage(
            list: () async => List.of(entries),
            download: (id) => api.download('ca', id),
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
    expect(files.saved, orderedEquals(files.document));
    expect(find.text('Comprovante salvo.'), findsOneWidget);
  });

  testWidgets('envia o comprovante ao Android para gravar em Downloads', (
    tester,
  ) async {
    const channel = MethodChannel('br.com.capp/pdf-downloads');
    final bytes = Uint8List.fromList([37, 80, 68, 70, 45]);
    MethodCall? saved;
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(channel, (
      call,
    ) async {
      saved = call;
      return true;
    });
    addTearDown(
      () => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        channel,
        null,
      ),
    );

    final success = await const PlatformMaterialDevice(saveToDownloads: true)
        .savePdf('comprovante.pdf', bytes);

    expect(success, isTrue);
    expect(saved?.method, 'save');
    expect(saved?.arguments, {'name': 'comprovante.pdf', 'bytes': bytes});
  }, variant: const TargetPlatformVariant({TargetPlatform.android}));
}
