import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:cerca/features/account/data/account_repository.dart';
import 'package:cerca/features/account/presentation/forgot_password_screen.dart';
import 'package:cerca/features/auth/domain/auth_user.dart';
import 'package:cerca/features/legal/legal_links.dart';

/// Week 5 of the MVP plan (docs/qa/vacios-mvp.md, MVP-06).
class _FakeAccounts extends AccountRepository {
  _FakeAccounts() : super(Dio());

  final asked = <String>[];

  @override
  Future<void> forgotPassword(String email) async => asked.add(email);
}

void main() {
  test('the account status comes with /me and is absent from a sign-in response', () {
    final fromMe = AuthUser.fromJson({
      'id': 'u',
      'email': 'rosa@example.com',
      'name': 'Rosa',
      'role': 'client',
      'created_at': '2026-11-29T10:00:00Z',
      'email_verified': false,
      'needs_terms': true,
    });
    expect(fromMe.emailVerified, isFalse);
    expect(fromMe.needsTerms, isTrue);

    final fromLogin = AuthUser.fromJson({
      'id': 'u',
      'email': 'rosa@example.com',
      'name': 'Rosa',
      'role': 'client',
      'created_at': '2026-11-29T10:00:00Z',
    });
    expect(fromLogin.emailVerified, isNull, reason: 'unknown, so "Verificar mi correo" stays hidden');
    expect(fromLogin.needsTerms, isNull, reason: 'unknown, so nobody is blocked by mistake');
  });

  test('the legal pages live on the API, under fixed paths', () {
    expect(LegalLinks.terms.path, '/legal/terminos');
    expect(LegalLinks.privacy.path, '/legal/privacidad');
    expect(LegalLinks.complaintsBook.path, '/libro-de-reclamaciones');
  });

  testWidgets('recovering the password asks for the email, then the code', (tester) async {
    final accounts = _FakeAccounts();
    await tester.pumpWidget(ProviderScope(
      overrides: [accountRepositoryProvider.overrideWithValue(accounts)],
      child: const MaterialApp(home: ForgotPasswordScreen()),
    ));

    await tester.tap(find.text('Enviar código'));
    await tester.pump();
    expect(find.text('Escribe el correo de tu cuenta.'), findsOneWidget);
    expect(accounts.asked, isEmpty);

    await tester.enterText(find.byType(TextField).first, 'rosa@example.com');
    await tester.tap(find.text('Enviar código'));
    await tester.pumpAndSettle();

    expect(accounts.asked, ['rosa@example.com']);
    // Worded so it says nothing about whether the address has an account.
    expect(find.textContaining('Si rosa@example.com tiene una cuenta'), findsOneWidget);
    expect(find.text('Código de 6 dígitos'), findsOneWidget);

    await tester.enterText(find.byType(TextField).at(1), '123');
    await tester.tap(find.text('Cambiar contraseña'));
    await tester.pump();
    expect(find.text('El código tiene 6 dígitos.'), findsOneWidget);
  });
}
