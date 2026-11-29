import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/network/api_exception.dart';
import '../../../core/theme/app_colors.dart';
import '../../auth/application/auth_controller.dart';
import '../../cerca/presentation/widgets/cerca_text_styles.dart';
import '../../legal/legal_links.dart';
import '../data/account_repository.dart';

/// "Tu cuenta", at the end of the client's Cuenta tab and the technician's
/// Perfil (docs/qa/vacios-mvp.md, MVP-06): verify the email, read the
/// terms and privacy policy, open the Libro de Reclamaciones, and delete
/// the account, which both stores require to be possible from the app.
class AccountSettingsSection extends ConsumerWidget {
  const AccountSettingsSection({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final user = ref.watch(authControllerProvider).value?.user;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text('Tu cuenta', style: CercaText.sora(fontSize: 15, fontWeight: FontWeight.w600)),
        const SizedBox(height: 8),
        if (user?.emailVerified == false)
          _Item(
            icon: Icons.mark_email_unread_outlined,
            label: 'Verificar mi correo',
            detail: user!.email,
            onTap: () => _verifyEmail(context, ref),
          ),
        _Item(
          icon: Icons.description_outlined,
          label: 'Términos y condiciones',
          onTap: () => LegalLinks.open(context, LegalLinks.terms),
        ),
        _Item(
          icon: Icons.privacy_tip_outlined,
          label: 'Política de privacidad',
          onTap: () => LegalLinks.open(context, LegalLinks.privacy),
        ),
        _Item(
          icon: Icons.menu_book_outlined,
          label: 'Libro de Reclamaciones',
          onTap: () => LegalLinks.open(context, LegalLinks.complaintsBook),
        ),
        _Item(
          icon: Icons.delete_forever_outlined,
          label: 'Eliminar mi cuenta',
          danger: true,
          onTap: () => _deleteAccount(context, ref),
        ),
      ],
    );
  }

  Future<void> _verifyEmail(BuildContext context, WidgetRef ref) async {
    final repository = ref.read(accountRepositoryProvider);
    try {
      await repository.requestEmailVerification();
    } catch (e) {
      if (context.mounted) _say(context, e is ApiException ? e.message : 'No se pudo enviar el código.');
      return;
    }
    if (!context.mounted) return;
    final verified = await showDialog<bool>(
      context: context,
      builder: (_) => _CodeDialog(
        email: ref.read(authControllerProvider).value?.user.email ?? '',
        verify: repository.verifyEmail,
      ),
    );
    if (verified == true) {
      ref.read(authControllerProvider.notifier).updateUser((user) => user.copyWith(emailVerified: true));
      if (context.mounted) _say(context, 'Tu correo quedó verificado.');
    }
  }

  Future<void> _deleteAccount(BuildContext context, WidgetRef ref) async {
    final deleted = await showDialog<bool>(
      context: context,
      builder: (_) => _DeleteDialog(delete: ref.read(accountRepositoryProvider).deleteAccount),
    );
    if (deleted != true) return;
    // The server already ended every session and forgot this phone, so
    // there is nothing left to unregister through the API.
    await ref.read(authControllerProvider.notifier).logout(sessionExpired: true);
  }

  static void _say(BuildContext context, String message) =>
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(message)));
}

class _Item extends StatelessWidget {
  const _Item({required this.icon, required this.label, required this.onTap, this.detail, this.danger = false});

  final IconData icon;
  final String label;
  final String? detail;
  final bool danger;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final color = danger ? AppColors.cercaDangerText : AppColors.cercaTextPrimary;
    return ListTile(
      contentPadding: EdgeInsets.zero,
      leading: Icon(icon, color: danger ? AppColors.cercaDangerText : AppColors.cercaPrimary),
      title: Text(label, style: CercaText.sora(fontSize: 14, fontWeight: FontWeight.w500, color: color)),
      subtitle: detail == null ? null : Text(detail!, style: CercaText.sora(fontSize: 12, color: AppColors.cercaTextSecondary)),
      trailing: const Icon(Icons.chevron_right_rounded, color: AppColors.cercaTextMuted),
      onTap: onTap,
    );
  }
}

/// Asks for the six digits sent to [email]. Pops `true` once verified.
class _CodeDialog extends StatefulWidget {
  const _CodeDialog({required this.email, required this.verify});

  final String email;
  final Future<void> Function(String code) verify;

  @override
  State<_CodeDialog> createState() => _CodeDialogState();
}

class _CodeDialogState extends State<_CodeDialog> {
  final _code = TextEditingController();
  String? _error;
  bool _busy = false;

  @override
  void dispose() {
    _code.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await widget.verify(_code.text);
      if (mounted) Navigator.of(context).pop(true);
    } catch (e) {
      if (mounted) setState(() => _error = e is ApiException ? e.message : 'No se pudo verificar.');
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: const Text('Verifica tu correo'),
      content: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Text('Te enviamos un código de 6 dígitos a ${widget.email}.'),
          const SizedBox(height: 12),
          TextField(
            controller: _code,
            keyboardType: TextInputType.number,
            maxLength: 6,
            autofillHints: const [AutofillHints.oneTimeCode],
            decoration: InputDecoration(labelText: 'Código', errorText: _error, counterText: ''),
          ),
        ],
      ),
      actions: [
        TextButton(onPressed: () => Navigator.of(context).pop(false), child: const Text('Cancelar')),
        TextButton(onPressed: _busy ? null : _submit, child: const Text('Verificar')),
      ],
    );
  }
}

/// Says what deleting means, then asks for the word. Pops `true` once the
/// server has deleted the account.
class _DeleteDialog extends StatefulWidget {
  const _DeleteDialog({required this.delete});

  final Future<void> Function(String confirmation) delete;

  @override
  State<_DeleteDialog> createState() => _DeleteDialogState();
}

class _DeleteDialogState extends State<_DeleteDialog> {
  final _word = TextEditingController();
  String? _error;
  bool _busy = false;

  @override
  void dispose() {
    _word.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    if (_word.text.trim() != 'ELIMINAR') {
      setState(() => _error = 'Escribe ELIMINAR, en mayúsculas.');
      return;
    }
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await widget.delete(_word.text);
      if (mounted) Navigator.of(context).pop(true);
    } catch (e) {
      if (mounted) setState(() => _error = e is ApiException ? e.message : 'No se pudo eliminar la cuenta.');
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: const Text('¿Eliminar tu cuenta?'),
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            'Borraremos tu nombre, correo, direcciones, documentos y mensajes, y se cerrarán todas tus sesiones. '
            'Tus solicitudes pendientes se cancelan. Esto no se puede deshacer.',
            style: CercaText.sora(fontSize: 13, color: AppColors.cercaTextSecondary, height: 1.45),
          ),
          const SizedBox(height: 12),
          TextField(
            controller: _word,
            textCapitalization: TextCapitalization.characters,
            decoration: InputDecoration(labelText: 'Escribe ELIMINAR para confirmar', errorText: _error),
          ),
        ],
      ),
      actions: [
        TextButton(onPressed: () => Navigator.of(context).pop(false), child: const Text('Volver')),
        TextButton(
          style: TextButton.styleFrom(foregroundColor: AppColors.cercaDangerText),
          onPressed: _busy ? null : _submit,
          child: Text(_busy ? 'Eliminando…' : 'Eliminar'),
        ),
      ],
    );
  }
}

/// Shown over the app to an account that has not accepted the current
/// terms (created before they existed). Nothing else can be done until
/// they are accepted, or the person signs out.
class TermsPrompt extends ConsumerStatefulWidget {
  const TermsPrompt({super.key});

  @override
  ConsumerState<TermsPrompt> createState() => _TermsPromptState();
}

class _TermsPromptState extends ConsumerState<TermsPrompt> {
  bool _accepted = false;
  bool _busy = false;

  Future<void> _accept() async {
    setState(() => _busy = true);
    try {
      await ref.read(accountRepositoryProvider).acceptTerms();
      ref.read(authControllerProvider.notifier).updateUser((user) => user.copyWith(needsTerms: false));
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text(e is ApiException ? e.message : 'No se pudo guardar. Inténtalo de nuevo.')),
        );
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final link = CercaText.sora(fontSize: 14, fontWeight: FontWeight.w600, color: AppColors.cercaPrimary)
        .copyWith(decoration: TextDecoration.underline);
    return Material(
      color: AppColors.cercaBackground,
      child: SafeArea(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              const Spacer(),
              Text('Actualizamos nuestros términos', style: CercaText.lora(fontSize: 24)),
              const SizedBox(height: 10),
              Text(
                'Para seguir usando Cerca, revisa y acepta los términos y la política de privacidad.',
                style: CercaText.sora(fontSize: 14, color: AppColors.cercaTextSecondary, height: 1.5),
              ),
              const SizedBox(height: 16),
              GestureDetector(onTap: () => LegalLinks.open(context, LegalLinks.terms), child: Text('Términos y condiciones', style: link)),
              const SizedBox(height: 8),
              GestureDetector(onTap: () => LegalLinks.open(context, LegalLinks.privacy), child: Text('Política de privacidad', style: link)),
              const SizedBox(height: 16),
              CheckboxListTile(
                contentPadding: EdgeInsets.zero,
                controlAffinity: ListTileControlAffinity.leading,
                value: _accepted,
                onChanged: (value) => setState(() => _accepted = value ?? false),
                title: Text('Los leí y los acepto', style: CercaText.sora(fontSize: 14)),
              ),
              const Spacer(),
              SizedBox(
                width: double.infinity,
                child: FilledButton(
                  onPressed: _accepted && !_busy ? _accept : null,
                  child: Text(_busy ? 'Guardando…' : 'Continuar'),
                ),
              ),
              TextButton(
                onPressed: () => ref.read(authControllerProvider.notifier).logout(),
                child: const Text('Cerrar sesión'),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
