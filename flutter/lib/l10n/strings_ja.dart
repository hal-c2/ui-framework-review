// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'strings.dart';

// ignore_for_file: type=lint

/// The translations for Japanese (`ja`).
class StringsJa extends Strings {
  StringsJa([String locale = 'ja']) : super(locale);

  @override
  String get appTitle => 'メール';

  @override
  String get inbox => '受信トレイ';

  @override
  String get sent => '送信済み';

  @override
  String get archive => 'アーカイブ';

  @override
  String get drafts => '下書き';

  @override
  String get searchPlaceholder => 'メールを検索';

  @override
  String count(int n, String count) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$count 件の会話',
    );
    return '$_temp0';
  }

  @override
  String get orderNewest => '新しい順';

  @override
  String get orderRelevance => '関連度順';

  @override
  String get empty => '一致する会話はありません';

  @override
  String get select => '会話を選択してください';

  @override
  String get reply => '返信';

  @override
  String get star => 'スター';

  @override
  String get unstar => 'スターを外す';

  @override
  String get unread => '未読にする';

  @override
  String get viewHtml => 'HTML';

  @override
  String get viewPlain => 'テキスト';

  @override
  String get remoteBlocked => 'リモート画像はブロックされています';

  @override
  String get remoteLoad => '画像を表示';

  @override
  String get headerTo => '宛先';

  @override
  String get headerCc => 'Cc';

  @override
  String more(String n) {
    return '他 $n 件';
  }

  @override
  String get open => '開く';

  @override
  String get save => '保存';

  @override
  String get composeTo => '宛先';

  @override
  String get composeCc => 'Cc';

  @override
  String get composeSubject => '件名';

  @override
  String get composeBody => '本文';

  @override
  String wrote(String date, String name) {
    return '$date、$name さんが書きました:';
  }

  @override
  String get saveDraft => '下書きを保存';

  @override
  String get discard => '破棄';

  @override
  String get errToRequired => '宛先を入力してください';

  @override
  String errToInvalid(String entry) {
    return 'メールアドレスではありません: $entry';
  }

  @override
  String get errSubjectLong => '200 文字以内で入力してください';

  @override
  String get errBodyLong => '100,000 文字以内で入力してください';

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
  String get unreadState => '未読';

  @override
  String get starredState => 'スター付き';

  @override
  String get attachmentState => '添付ファイルあり';

  @override
  String get themeToggleDark => 'ダークテーマに切り替え';

  @override
  String get themeToggleLight => 'ライトテーマに切り替え';

  @override
  String get preview => '画像のプレビュー';

  @override
  String get loading => 'メールを読み込んでいます…';
}
