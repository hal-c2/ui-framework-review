// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Japanese (`ja`).
class AppLocalizationsJa extends AppLocalizations {
  AppLocalizationsJa([String locale = 'ja']) : super(locale);

  @override
  String get appTitle => '受信トレイ';

  @override
  String get navInbox => '受信トレイ';

  @override
  String get navAssigned => '自分の担当';

  @override
  String get navStarred => 'スター付き';

  @override
  String get navClosed => 'クローズ済み';

  @override
  String get navLabels => 'ラベル';

  @override
  String get searchPlaceholder => '課題を検索';

  @override
  String get sortUpdated => '更新日';

  @override
  String get sortCreated => '作成日';

  @override
  String get sortPriority => '優先度';

  @override
  String get sortTitle => 'タイトル';

  @override
  String get newIssue => '新しい課題';

  @override
  String get empty => '一致する課題はありません';

  @override
  String get select => '課題を選択してください';

  @override
  String get tabConversation => '会話';

  @override
  String get tabEdit => '編集';

  @override
  String get tabInsights => '分析';

  @override
  String get statusOpen => 'オープン';

  @override
  String get statusClosed => 'クローズ';

  @override
  String get actionClose => '課題をクローズ';

  @override
  String get actionReopen => '再オープン';

  @override
  String get fieldTitle => 'タイトル';

  @override
  String get fieldTags => 'タグ';

  @override
  String get fieldPriority => '優先度';

  @override
  String get fieldAssignee => '担当者';

  @override
  String get fieldBody => '説明';

  @override
  String get priority0 => '緊急';

  @override
  String get priority1 => '高';

  @override
  String get priority2 => '中';

  @override
  String get priority3 => '低';

  @override
  String get nobody => '未割り当て';

  @override
  String get save => '保存';

  @override
  String get cancel => 'キャンセル';

  @override
  String get errTitleRequired => 'タイトルは必須です';

  @override
  String get errTitleLong => '120 文字以内で入力してください';

  @override
  String get errTags => 'タグは半角小文字の単語にしてください';

  @override
  String get errTagsMany => 'タグは 6 個までです';

  @override
  String get errBodyLong => '10,000 文字以内で入力してください';

  @override
  String get settings => '設定';

  @override
  String get language => '言語';

  @override
  String get theme => 'テーマ';

  @override
  String get light => 'ライト';

  @override
  String get dark => 'ダーク';

  @override
  String get system => 'システム';

  @override
  String get reduce => '動きを減らす';

  @override
  String get close => '閉じる';

  @override
  String get chartTitle => '週ごとの作成数';

  @override
  String get justNow => 'たった今';

  @override
  String get themeToggle => 'テーマを切り替え';

  @override
  String get sortBy => '並べ替え';

  @override
  String get languageEnglish => 'English';

  @override
  String get languageJapanese => '日本語';

  @override
  String get byStatus => 'ステータス別';

  @override
  String get byPriority => '優先度別';

  @override
  String get assignedTo => '担当者';

  @override
  String count(int n) {
    final intl.NumberFormat nNumberFormat = intl.NumberFormat.decimalPattern(
      localeName,
    );
    final String nString = nNumberFormat.format(n);

    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$nString 件',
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
      other: '$nString 日前',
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
      other: '$nString 時間前',
    );
    return '$_temp0';
  }

  @override
  String rowLabel(String title, String position, String total) {
    return '$title、$total 件中 $position 件目';
  }
}
