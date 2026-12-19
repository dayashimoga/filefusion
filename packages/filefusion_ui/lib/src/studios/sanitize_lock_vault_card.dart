import 'package:flutter/material.dart';
import '../theme/color_palette.dart';
import '../theme/theme_tokens.dart';

/// Evaluates passphrase strength (`Weak`, `Fair`, `Strong`) without storing or logging secrets.
String evaluateVaultPassphraseStrength(String passphrase) {
  if (passphrase.length < 8) return 'Weak';
  var classes = 0;
  if (RegExp(r'[a-z]').hasMatch(passphrase)) classes++;
  if (RegExp(r'[A-Z]').hasMatch(passphrase)) classes++;
  if (RegExp(r'[0-9]').hasMatch(passphrase)) classes++;
  if (RegExp(r'[^a-zA-Z0-9]').hasMatch(passphrase)) classes++;
  if (passphrase.length >= 12 && classes >= 3) return 'Strong';
  if (passphrase.length >= 8 && classes >= 2) return 'Fair';
  return 'Weak';
}

/// Interactive **Sanitize & Lock Privacy Vault** card (`17.2.3`, `FR-SEC-001`, `FR-SEC-002`):
/// combines EXIF/metadata scrubbing, archive-bomb quarantine guards, and `.ffenc`
/// (`Argon2id` + `AES-256-GCM`) authenticated encryption.
class SanitizeLockVaultCard extends StatefulWidget {
  const SanitizeLockVaultCard({
    super.key,
    required this.onExecuteAction,
    this.hasFiles = true,
  });

  final ValueChanged<String> onExecuteAction;
  final bool hasFiles;

  @override
  State<SanitizeLockVaultCard> createState() => _SanitizeLockVaultCardState();
}

class _SanitizeLockVaultCardState extends State<SanitizeLockVaultCard> {
  bool _scrubMetadata = true;
  bool _quarantineBombs = true;
  bool _encryptFfenc = true;
  final TextEditingController _passController = TextEditingController();
  String _passphrase = '';

  @override
  void dispose() {
    _passController.dispose();
    super.dispose();
  }

  void _triggerSanitizeAndLock() {
    final payload = Uri(
      path: 'vault_sanitize_lock',
      queryParameters: {
        'scrub': '$_scrubMetadata',
        'quarantine': '$_quarantineBombs',
        'encrypt': '$_encryptFfenc',
        'kdf': 'argon2id',
        'cipher': 'aes256_gcm',
      },
    ).toString();
    widget.onExecuteAction(payload);
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final primary = theme.colorScheme.primary;
    final border = isDark ? FileFusionColors.darkBorder : FileFusionColors.lightBorder;
    final cardBg = isDark ? FileFusionColors.darkSurfaceCard : FileFusionColors.lightSurfaceCard;
    final muted = isDark ? FileFusionColors.darkTextSecondary : FileFusionColors.lightTextSecondary;
    final strength = evaluateVaultPassphraseStrength(_passphrase);
    final strengthColor = strength == 'Strong'
        ? (isDark ? FileFusionColors.darkSuccess : FileFusionColors.lightSuccess)
        : strength == 'Fair'
            ? (isDark ? FileFusionColors.darkWarning : FileFusionColors.lightWarning)
            : (isDark ? FileFusionColors.darkDanger : FileFusionColors.lightDanger);

    return Container(
      key: const Key('sanitize_lock_vault_card'),
      padding: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: cardBg,
        borderRadius: FileFusionRadii.radiusMd,
        border: Border.all(color: border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Icon(Icons.lock_outline_rounded, size: 20, color: primary),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Sanitize & Lock Privacy Vault',
                  style: theme.textTheme.titleSmall?.copyWith(fontWeight: FontWeight.w700),
                ),
              ),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                decoration: BoxDecoration(
                  color: primary.withValues(alpha: 0.14),
                  borderRadius: FileFusionRadii.radiusPill,
                ),
                child: Text(
                  'Argon2id + AES-256-GCM',
                  style: TextStyle(fontSize: 10, fontWeight: FontWeight.w700, color: primary),
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Text(
            'Runs 100% offline: strips hidden metadata, enforces archive-bomb limits, and seals output in `.ffenc`.',
            style: TextStyle(fontSize: 12, color: muted),
          ),
          const SizedBox(height: 10),
          SwitchListTile.adaptive(
            dense: true,
            contentPadding: EdgeInsets.zero,
            title: const Text('EXIF / GPS / XMP Metadata Scrub', style: TextStyle(fontSize: 13)),
            value: _scrubMetadata,
            onChanged: (v) => setState(() => _scrubMetadata = v),
          ),
          SwitchListTile.adaptive(
            dense: true,
            contentPadding: EdgeInsets.zero,
            title: const Text('Archive-Bomb Quarantine Gate (100:1 / depth 3)', style: TextStyle(fontSize: 13)),
            value: _quarantineBombs,
            onChanged: (v) => setState(() => _quarantineBombs = v),
          ),
          SwitchListTile.adaptive(
            dense: true,
            contentPadding: EdgeInsets.zero,
            title: const Text('Seal in Encrypted Vault (.ffenc)', style: TextStyle(fontSize: 13)),
            value: _encryptFfenc,
            onChanged: (v) => setState(() => _encryptFfenc = v),
          ),
          if (_encryptFfenc) ...[
            const SizedBox(height: 6),
            TextField(
              key: const Key('vault_passphrase_input'),
              controller: _passController,
              obscureText: true,
              onChanged: (v) => setState(() => _passphrase = v),
              decoration: InputDecoration(
                labelText: 'Vault Passphrase',
                helperText: _passphrase.isEmpty ? 'Minimum 8 chars recommended.' : 'Strength: $strength',
                helperStyle: TextStyle(color: _passphrase.isEmpty ? muted : strengthColor, fontWeight: FontWeight.w600),
              ),
            ),
          ],
          const SizedBox(height: 12),
          FilledButton.icon(
            key: const Key('vault_sanitize_lock_btn'),
            onPressed: widget.hasFiles && (!_encryptFfenc || _passphrase.length >= 4) ? _triggerSanitizeAndLock : null,
            icon: const Icon(Icons.security_rounded, size: 16),
            label: const Text('Run Sanitize & Lock'),
          ),
        ],
      ),
    );
  }
}
