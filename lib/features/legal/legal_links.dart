import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../core/network/api_client.dart';

/// The legal pages, served by the backend (`backend/src/features/legal`),
/// so the app, the store listing and anyone without the app share one URL
/// each (docs/qa/vacios-mvp.md, MVP-06).
class LegalLinks {
  LegalLinks._();

  static Uri get terms => Uri.parse('$apiBaseUrl/legal/terminos');
  static Uri get privacy => Uri.parse('$apiBaseUrl/legal/privacidad');
  static Uri get complaintsBook => Uri.parse('$apiBaseUrl/libro-de-reclamaciones');

  /// Opens [uri] in the browser, and says so when it cannot.
  static Future<void> open(BuildContext context, Uri uri) async {
    final opened = await launchUrl(uri, mode: LaunchMode.externalApplication);
    if (!opened && context.mounted) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('No se pudo abrir la página. Revisa tu conexión.')),
      );
    }
  }
}
