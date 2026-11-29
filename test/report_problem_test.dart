import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:cerca/core/network/api_exception.dart';
import 'package:cerca/features/job_request/application/job_session_controller.dart';
import 'package:cerca/features/job_request/data/job_repository.dart';
import 'package:cerca/features/moderation/report_problem_sheet.dart';

/// Week 6 of the MVP plan (docs/qa/vacios-mvp.md, MVP-13).
class _FakeJobs extends JobRepository {
  _FakeJobs({this.refuseWith}) : super(Dio());

  final String? refuseWith;
  final sent = <(String, String, String)>[];

  @override
  Future<void> reportProblem(String jobId, {required String reason, String detail = ''}) async {
    if (refuseWith != null) throw ApiException(message: refuseWith!, statusCode: 409);
    sent.add((jobId, reason, detail));
  }
}

Future<void> _open(WidgetTester tester, _FakeJobs jobs) async {
  await tester.pumpWidget(ProviderScope(
    overrides: [jobRepositoryProvider.overrideWithValue(jobs)],
    child: const MaterialApp(
      home: Scaffold(body: ReportProblemButton(jobId: 'job-1', otherParty: 'el técnico')),
    ),
  ));
  await tester.tap(find.text('Reportar un problema'));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('a report needs a reason, and a safety one points to the police', (tester) async {
    final jobs = _FakeJobs();
    await _open(tester, jobs);

    await tester.tap(find.text('Enviar reporte'));
    await tester.pump();
    expect(find.text('Elige qué pasó.'), findsOneWidget);
    expect(jobs.sent, isEmpty);

    await tester.tap(find.text('Me sentí inseguro o hubo un riesgo'));
    await tester.pump();
    expect(find.textContaining('llama al 105'), findsOneWidget);

    await tester.enterText(find.byType(TextField), 'Llegó con otra persona y se puso agresivo.');
    await tester.ensureVisible(find.text('Enviar reporte'));
    await tester.tap(find.text('Enviar reporte'));
    await tester.pumpAndSettle();

    expect(jobs.sent, [('job-1', 'safety', 'Llegó con otra persona y se puso agresivo.')]);
    expect(find.text('Enviar reporte'), findsNothing, reason: 'the sheet closes');
    expect(find.textContaining('Recibimos tu reporte'), findsOneWidget);
  });

  testWidgets("the server's refusal is shown in the sheet", (tester) async {
    final jobs = _FakeJobs(refuseWith: 'ya enviaste un reporte de este trabajo; lo estamos revisando');
    await _open(tester, jobs);

    await tester.tap(find.text('No se presentó o no respondió'));
    await tester.tap(find.text('Enviar reporte'));
    await tester.pumpAndSettle();

    expect(find.textContaining('ya enviaste un reporte'), findsOneWidget);
    expect(find.text('Enviar reporte'), findsOneWidget, reason: 'still open, to read why');
  });

  test('the reasons are the ones the backend accepts', () {
    expect(reportReasons.map((r) => r.$1), ['no_show', 'safety', 'harassment', 'fraud', 'quality', 'other']);
  });
}
