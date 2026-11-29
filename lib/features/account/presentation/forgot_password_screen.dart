import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../../core/network/api_exception.dart';
import '../../../core/router/back_navigation.dart';
import '../../../core/router/route_paths.dart';
import '../../../core/theme/app_colors.dart';
import '../../cerca/presentation/widgets/back_circle_button.dart';
import '../../cerca/presentation/widgets/cerca_text_styles.dart';
import '../../cerca/presentation/widgets/primary_action_button.dart';
import '../data/account_repository.dart';

/// "¿Olvidaste tu contraseña?" (docs/qa/vacios-mvp.md, MVP-06). Two steps:
/// the email the code goes to, then the code and the new password.
///
/// The first step always moves on, whether or not the address has an
/// account: the backend does not say, and neither does this screen.
class ForgotPasswordScreen extends ConsumerStatefulWidget {
  const ForgotPasswordScreen({super.key});

  @override
  ConsumerState<ForgotPasswordScreen> createState() => _ForgotPasswordScreenState();
}

class _ForgotPasswordScreenState extends ConsumerState<ForgotPasswordScreen> {
  final _email = TextEditingController();
  final _code = TextEditingController();
  final _password = TextEditingController();
  bool _codeSent = false;
  bool _busy = false;
  String? _error;

  @override
  void dispose() {
    _email.dispose();
    _code.dispose();
    _password.dispose();
    super.dispose();
  }

  Future<void> _run(Future<void> Function() action, {String fallback = 'No se pudo completar. Inténtalo de nuevo.'}) async {
    if (_busy) return;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await action();
    } catch (e) {
      if (mounted) setState(() => _error = e is ApiException ? e.message : fallback);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _sendCode() async {
    if (!_email.text.contains('@')) {
      setState(() => _error = 'Escribe el correo de tu cuenta.');
      return;
    }
    await _run(() async {
      await ref.read(accountRepositoryProvider).forgotPassword(_email.text);
      if (mounted) setState(() => _codeSent = true);
    });
  }

  Future<void> _reset() async {
    if (_code.text.trim().length != 6) {
      setState(() => _error = 'El código tiene 6 dígitos.');
      return;
    }
    if (_password.text.length < 8) {
      setState(() => _error = 'La nueva contraseña debe tener al menos 8 caracteres.');
      return;
    }
    await _run(() async {
      await ref
          .read(accountRepositoryProvider)
          .resetPassword(email: _email.text, code: _code.text, newPassword: _password.text);
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('Listo. Ingresa con tu nueva contraseña.')),
      );
      context.go(RoutePaths.login);
    });
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cercaBackground,
      body: SafeArea(
        child: Column(
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(20, 20, 20, 6),
              child: Row(children: [BackCircleButton(onTap: () => context.goBack(RoutePaths.login))]),
            ),
            Expanded(
              child: SingleChildScrollView(
                padding: const EdgeInsets.fromLTRB(24, 8, 24, 24),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Recupera tu contraseña', style: CercaText.lora(fontSize: 24)),
                    const SizedBox(height: 8),
                    Text(
                      _codeSent
                          ? 'Si ${_email.text.trim()} tiene una cuenta, te enviamos un código de 6 dígitos. '
                              'Vence en 15 minutos.'
                          : 'Te enviaremos un código a tu correo para que crees una nueva contraseña.',
                      style: CercaText.sora(fontSize: 14, color: AppColors.cercaTextSecondary, height: 1.5),
                    ),
                    const SizedBox(height: 20),
                    TextField(
                      controller: _email,
                      enabled: !_codeSent,
                      keyboardType: TextInputType.emailAddress,
                      autofillHints: const [AutofillHints.email],
                      decoration: const InputDecoration(labelText: 'Correo electrónico'),
                    ),
                    if (_codeSent) ...[
                      const SizedBox(height: 12),
                      TextField(
                        controller: _code,
                        keyboardType: TextInputType.number,
                        maxLength: 6,
                        autofillHints: const [AutofillHints.oneTimeCode],
                        decoration: const InputDecoration(labelText: 'Código de 6 dígitos', counterText: ''),
                      ),
                      const SizedBox(height: 12),
                      TextField(
                        controller: _password,
                        obscureText: true,
                        autofillHints: const [AutofillHints.newPassword],
                        decoration: const InputDecoration(labelText: 'Nueva contraseña (mín. 8 caracteres)'),
                      ),
                      const SizedBox(height: 6),
                      TextButton(
                        onPressed: _busy
                            ? null
                            : () => setState(() {
                                  _codeSent = false;
                                  _code.clear();
                                  _error = null;
                                }),
                        child: const Text('No me llegó: usar otro correo o pedir otro código'),
                      ),
                    ],
                    if (_error != null) ...[
                      const SizedBox(height: 10),
                      Text(_error!, style: CercaText.sora(fontSize: 13, color: AppColors.cercaDangerText)),
                    ],
                  ],
                ),
              ),
            ),
            PrimaryActionButton(
              label: _busy ? 'Enviando…' : (_codeSent ? 'Cambiar contraseña' : 'Enviar código'),
              enabled: !_busy,
              onTap: _codeSent ? _reset : _sendCode,
            ),
          ],
        ),
      ),
    );
  }
}
