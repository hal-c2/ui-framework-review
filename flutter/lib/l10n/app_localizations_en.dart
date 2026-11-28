// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class AppLocalizationsEn extends AppLocalizations {
  AppLocalizationsEn([String locale = 'en']) : super(locale);

  @override
  String get appTitle => 'Inbox';

  @override
  String get navInbox => 'Inbox';

  @override
  String get navAssigned => 'Assigned to me';

  @override
  String get navStarred => 'Starred';

  @override
  String get navClosed => 'Closed';

  @override
  String get navLabels => 'Labels';

  @override
  String get searchPlaceholder => 'Search issues';

  @override
  String get sortUpdated => 'Updated';

  @override
  String get sortCreated => 'Created';

  @override
  String get sortPriority => 'Priority';

  @override
  String get sortTitle => 'Title';

  @override
  String get newIssue => 'New issue';

  @override
  String get empty => 'No issues match';

  @override
  String get select => 'Select an issue';

  @override
  String get tabConversation => 'Conversation';

  @override
  String get tabEdit => 'Edit';

  @override
  String get tabInsights => 'Insights';

  @override
  String get statusOpen => 'Open';

  @override
  String get statusClosed => 'Closed';

  @override
  String get actionClose => 'Close issue';

  @override
  String get actionReopen => 'Reopen';

  @override
  String get fieldTitle => 'Title';

  @override
  String get fieldTags => 'Tags';

  @override
  String get fieldPriority => 'Priority';

  @override
  String get fieldAssignee => 'Assignee';

  @override
  String get fieldBody => 'Description';

  @override
  String get priority0 => 'Urgent';

  @override
  String get priority1 => 'High';

  @override
  String get priority2 => 'Normal';

  @override
  String get priority3 => 'Low';

  @override
  String get nobody => 'Nobody';

  @override
  String get save => 'Save';

  @override
  String get cancel => 'Cancel';

  @override
  String get errTitleRequired => 'Title is required';

  @override
  String get errTitleLong => 'At most 120 characters';

  @override
  String get errTags => 'Tags are lowercase words';

  @override
  String get errTagsMany => 'At most 6 tags';

  @override
  String get errBodyLong => 'At most 10 000 characters';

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
  String get chartTitle => 'Created per week';

  @override
  String get justNow => 'just now';

  @override
  String get themeToggle => 'Toggle theme';

  @override
  String get sortBy => 'Sort by';

  @override
  String get languageEnglish => 'English';

  @override
  String get languageJapanese => '日本語';

  @override
  String get byStatus => 'By status';

  @override
  String get byPriority => 'By priority';

  @override
  String get assignedTo => 'Assigned to';

  @override
  String count(int n) {
    final intl.NumberFormat nNumberFormat = intl.NumberFormat.decimalPattern(
      localeName,
    );
    final String nString = nNumberFormat.format(n);

    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$nString issues',
      one: '1 issue',
    );
    return '$_temp0';
  }

  @override
  String daysAgo(int n) {
    final intl.NumberFormat nNumberFormat = intl.NumberFormat.decimalPattern(
      localeName,
    );
    final String nString = nNumberFormat.format(n);

    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$nString days ago',
      one: '1 day ago',
    );
    return '$_temp0';
  }

  @override
  String hoursAgo(int n) {
    final intl.NumberFormat nNumberFormat = intl.NumberFormat.decimalPattern(
      localeName,
    );
    final String nString = nNumberFormat.format(n);

    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$nString hours ago',
      one: '1 hour ago',
    );
    return '$_temp0';
  }

  @override
  String rowLabel(String title, String position, String total) {
    return '$title, $position of $total';
  }
}
