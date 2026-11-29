// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'strings.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class StringsEn extends Strings {
  StringsEn([String locale = 'en']) : super(locale);

  @override
  String get appTitle => 'Mail';

  @override
  String get inbox => 'Inbox';

  @override
  String get sent => 'Sent';

  @override
  String get archive => 'Archive';

  @override
  String get drafts => 'Drafts';

  @override
  String get searchPlaceholder => 'Search mail';

  @override
  String count(int n, String count) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$count conversations',
      one: '1 conversation',
    );
    return '$_temp0';
  }

  @override
  String get orderNewest => 'Newest first';

  @override
  String get orderRelevance => 'Best match';

  @override
  String get empty => 'No conversations match';

  @override
  String get select => 'Select a conversation';

  @override
  String get reply => 'Reply';

  @override
  String get star => 'Star';

  @override
  String get unstar => 'Unstar';

  @override
  String get unread => 'Mark unread';

  @override
  String get viewHtml => 'HTML';

  @override
  String get viewPlain => 'Plain';

  @override
  String get remoteBlocked => 'Remote images are blocked';

  @override
  String get remoteLoad => 'Load images';

  @override
  String get headerTo => 'To';

  @override
  String get headerCc => 'Cc';

  @override
  String more(String n) {
    return '+ $n more';
  }

  @override
  String get open => 'Open';

  @override
  String get save => 'Save';

  @override
  String get composeTo => 'To';

  @override
  String get composeCc => 'Cc';

  @override
  String get composeSubject => 'Subject';

  @override
  String get composeBody => 'Message';

  @override
  String wrote(String date, String name) {
    return 'On $date, $name wrote:';
  }

  @override
  String get saveDraft => 'Save draft';

  @override
  String get discard => 'Discard';

  @override
  String get errToRequired => 'Add a recipient';

  @override
  String errToInvalid(String entry) {
    return 'Not an email address: $entry';
  }

  @override
  String get errSubjectLong => 'At most 200 characters';

  @override
  String get errBodyLong => 'At most 100,000 characters';

  @override
  String get settings => 'Settings';

  @override
  String get language => 'Language';

  @override
  String get theme => 'Theme';

  @override
  String get light => 'Light';

  @override
  String get dark => 'Dark';

  @override
  String get system => 'System';

  @override
  String get reduce => 'Reduce motion';

  @override
  String get close => 'Close';

  @override
  String get unreadState => 'unread';

  @override
  String get starredState => 'starred';

  @override
  String get attachmentState => 'has attachments';

  @override
  String get themeToggleDark => 'Switch to dark theme';

  @override
  String get themeToggleLight => 'Switch to light theme';

  @override
  String get preview => 'Image preview';

  @override
  String get loading => 'Loading mail…';
}
