import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:intl/intl.dart' as intl;

import 'strings_en.dart';
import 'strings_ja.dart';

// ignore_for_file: type=lint

/// Callers can lookup localized strings with an instance of Strings
/// returned by `Strings.of(context)`.
///
/// Applications need to include `Strings.delegate()` in their app's
/// `localizationDelegates` list, and the locales they support in the app's
/// `supportedLocales` list. For example:
///
/// ```dart
/// import 'l10n/strings.dart';
///
/// return MaterialApp(
///   localizationsDelegates: Strings.localizationsDelegates,
///   supportedLocales: Strings.supportedLocales,
///   home: MyApplicationHome(),
/// );
/// ```
///
/// ## Update pubspec.yaml
///
/// Please make sure to update your pubspec.yaml to include the following
/// packages:
///
/// ```yaml
/// dependencies:
///   # Internationalization support.
///   flutter_localizations:
///     sdk: flutter
///   intl: any # Use the pinned version from flutter_localizations
///
///   # Rest of dependencies
/// ```
///
/// ## iOS Applications
///
/// iOS applications define key application metadata, including supported
/// locales, in an Info.plist file that is built into the application bundle.
/// To configure the locales supported by your app, you’ll need to edit this
/// file.
///
/// First, open your project’s ios/Runner.xcworkspace Xcode workspace file.
/// Then, in the Project Navigator, open the Info.plist file under the Runner
/// project’s Runner folder.
///
/// Next, select the Information Property List item, select Add Item from the
/// Editor menu, then select Localizations from the pop-up menu.
///
/// Select and expand the newly-created Localizations item then, for each
/// locale your application supports, add a new item and select the locale
/// you wish to add from the pop-up menu in the Value field. This list should
/// be consistent with the languages listed in the Strings.supportedLocales
/// property.
abstract class Strings {
  Strings(String locale)
    : localeName = intl.Intl.canonicalizedLocale(locale.toString());

  final String localeName;

  static Strings of(BuildContext context) {
    return Localizations.of<Strings>(context, Strings)!;
  }

  static const LocalizationsDelegate<Strings> delegate = _StringsDelegate();

  /// A list of this localizations delegate along with the default localizations
  /// delegates.
  ///
  /// Returns a list of localizations delegates containing this delegate along with
  /// GlobalMaterialLocalizations.delegate, GlobalCupertinoLocalizations.delegate,
  /// and GlobalWidgetsLocalizations.delegate.
  ///
  /// Additional delegates can be added by appending to this list in
  /// MaterialApp. This list does not have to be used at all if a custom list
  /// of delegates is preferred or required.
  static const List<LocalizationsDelegate<dynamic>> localizationsDelegates =
      <LocalizationsDelegate<dynamic>>[
        delegate,
        GlobalMaterialLocalizations.delegate,
        GlobalCupertinoLocalizations.delegate,
        GlobalWidgetsLocalizations.delegate,
      ];

  /// A list of this localizations delegate's supported locales.
  static const List<Locale> supportedLocales = <Locale>[
    Locale('en'),
    Locale('ja'),
  ];

  /// No description provided for @appTitle.
  ///
  /// In en, this message translates to:
  /// **'Mail'**
  String get appTitle;

  /// No description provided for @inbox.
  ///
  /// In en, this message translates to:
  /// **'Inbox'**
  String get inbox;

  /// No description provided for @sent.
  ///
  /// In en, this message translates to:
  /// **'Sent'**
  String get sent;

  /// No description provided for @archive.
  ///
  /// In en, this message translates to:
  /// **'Archive'**
  String get archive;

  /// No description provided for @drafts.
  ///
  /// In en, this message translates to:
  /// **'Drafts'**
  String get drafts;

  /// No description provided for @searchPlaceholder.
  ///
  /// In en, this message translates to:
  /// **'Search mail'**
  String get searchPlaceholder;

  /// No description provided for @count.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 conversation} other{{count} conversations}}'**
  String count(int n, String count);

  /// No description provided for @orderNewest.
  ///
  /// In en, this message translates to:
  /// **'Newest first'**
  String get orderNewest;

  /// No description provided for @orderRelevance.
  ///
  /// In en, this message translates to:
  /// **'Best match'**
  String get orderRelevance;

  /// No description provided for @empty.
  ///
  /// In en, this message translates to:
  /// **'No conversations match'**
  String get empty;

  /// No description provided for @select.
  ///
  /// In en, this message translates to:
  /// **'Select a conversation'**
  String get select;

  /// No description provided for @reply.
  ///
  /// In en, this message translates to:
  /// **'Reply'**
  String get reply;

  /// No description provided for @star.
  ///
  /// In en, this message translates to:
  /// **'Star'**
  String get star;

  /// No description provided for @unstar.
  ///
  /// In en, this message translates to:
  /// **'Unstar'**
  String get unstar;

  /// No description provided for @unread.
  ///
  /// In en, this message translates to:
  /// **'Mark unread'**
  String get unread;

  /// No description provided for @viewHtml.
  ///
  /// In en, this message translates to:
  /// **'HTML'**
  String get viewHtml;

  /// No description provided for @viewPlain.
  ///
  /// In en, this message translates to:
  /// **'Plain'**
  String get viewPlain;

  /// No description provided for @remoteBlocked.
  ///
  /// In en, this message translates to:
  /// **'Remote images are blocked'**
  String get remoteBlocked;

  /// No description provided for @remoteLoad.
  ///
  /// In en, this message translates to:
  /// **'Load images'**
  String get remoteLoad;

  /// No description provided for @headerTo.
  ///
  /// In en, this message translates to:
  /// **'To'**
  String get headerTo;

  /// No description provided for @headerCc.
  ///
  /// In en, this message translates to:
  /// **'Cc'**
  String get headerCc;

  /// No description provided for @more.
  ///
  /// In en, this message translates to:
  /// **'+ {n} more'**
  String more(String n);

  /// No description provided for @open.
  ///
  /// In en, this message translates to:
  /// **'Open'**
  String get open;

  /// No description provided for @save.
  ///
  /// In en, this message translates to:
  /// **'Save'**
  String get save;

  /// No description provided for @composeTo.
  ///
  /// In en, this message translates to:
  /// **'To'**
  String get composeTo;

  /// No description provided for @composeCc.
  ///
  /// In en, this message translates to:
  /// **'Cc'**
  String get composeCc;

  /// No description provided for @composeSubject.
  ///
  /// In en, this message translates to:
  /// **'Subject'**
  String get composeSubject;

  /// No description provided for @composeBody.
  ///
  /// In en, this message translates to:
  /// **'Message'**
  String get composeBody;

  /// No description provided for @wrote.
  ///
  /// In en, this message translates to:
  /// **'On {date}, {name} wrote:'**
  String wrote(String date, String name);

  /// No description provided for @saveDraft.
  ///
  /// In en, this message translates to:
  /// **'Save draft'**
  String get saveDraft;

  /// No description provided for @discard.
  ///
  /// In en, this message translates to:
  /// **'Discard'**
  String get discard;

  /// No description provided for @errToRequired.
  ///
  /// In en, this message translates to:
  /// **'Add a recipient'**
  String get errToRequired;

  /// No description provided for @errToInvalid.
  ///
  /// In en, this message translates to:
  /// **'Not an email address: {entry}'**
  String errToInvalid(String entry);

  /// No description provided for @errSubjectLong.
  ///
  /// In en, this message translates to:
  /// **'At most 200 characters'**
  String get errSubjectLong;

  /// No description provided for @errBodyLong.
  ///
  /// In en, this message translates to:
  /// **'At most 100,000 characters'**
  String get errBodyLong;

  /// No description provided for @settings.
  ///
  /// In en, this message translates to:
  /// **'Settings'**
  String get settings;

  /// No description provided for @language.
  ///
  /// In en, this message translates to:
  /// **'Language'**
  String get language;

  /// No description provided for @theme.
  ///
  /// In en, this message translates to:
  /// **'Theme'**
  String get theme;

  /// No description provided for @light.
  ///
  /// In en, this message translates to:
  /// **'Light'**
  String get light;

  /// No description provided for @dark.
  ///
  /// In en, this message translates to:
  /// **'Dark'**
  String get dark;

  /// No description provided for @system.
  ///
  /// In en, this message translates to:
  /// **'System'**
  String get system;

  /// No description provided for @reduce.
  ///
  /// In en, this message translates to:
  /// **'Reduce motion'**
  String get reduce;

  /// No description provided for @close.
  ///
  /// In en, this message translates to:
  /// **'Close'**
  String get close;

  /// No description provided for @unreadState.
  ///
  /// In en, this message translates to:
  /// **'unread'**
  String get unreadState;

  /// No description provided for @starredState.
  ///
  /// In en, this message translates to:
  /// **'starred'**
  String get starredState;

  /// No description provided for @attachmentState.
  ///
  /// In en, this message translates to:
  /// **'has attachments'**
  String get attachmentState;

  /// No description provided for @themeToggleDark.
  ///
  /// In en, this message translates to:
  /// **'Switch to dark theme'**
  String get themeToggleDark;

  /// No description provided for @themeToggleLight.
  ///
  /// In en, this message translates to:
  /// **'Switch to light theme'**
  String get themeToggleLight;

  /// No description provided for @preview.
  ///
  /// In en, this message translates to:
  /// **'Image preview'**
  String get preview;

  /// No description provided for @loading.
  ///
  /// In en, this message translates to:
  /// **'Loading mail…'**
  String get loading;
}

class _StringsDelegate extends LocalizationsDelegate<Strings> {
  const _StringsDelegate();

  @override
  Future<Strings> load(Locale locale) {
    return SynchronousFuture<Strings>(lookupStrings(locale));
  }

  @override
  bool isSupported(Locale locale) =>
      <String>['en', 'ja'].contains(locale.languageCode);

  @override
  bool shouldReload(_StringsDelegate old) => false;
}

Strings lookupStrings(Locale locale) {
  // Lookup logic when only language code is specified.
  switch (locale.languageCode) {
    case 'en':
      return StringsEn();
    case 'ja':
      return StringsJa();
  }

  throw FlutterError(
    'Strings.delegate failed to load unsupported locale "$locale". This is likely '
    'an issue with the localizations generation tool. Please file an issue '
    'on GitHub with a reproducible sample app and the gen-l10n configuration '
    'that was used.',
  );
}
