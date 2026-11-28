import 'dart:convert';
import 'dart:io';
import 'dart:isolate';

/// The fixture's "now": never the wall clock (SPEC §1).
final DateTime kNow = DateTime.utc(2026, 11, 27, 12);
const String kMe = 'Ada Okafor';

class Issue {
  Issue({
    required this.id,
    required this.title,
    required this.author,
    required this.assignee,
    required this.avatar,
    required this.status,
    required this.priority,
    required this.tags,
    required this.starred,
    required this.comments,
    required this.created,
    required this.updated,
    required this.body,
  }) {
    reindex();
  }

  factory Issue.fromJson(Map<String, dynamic> j) => Issue(
        id: j['id'] as int,
        title: j['title'] as String,
        author: j['author'] as String,
        assignee: j['assignee'] as String,
        avatar: j['avatar'] as String,
        status: j['status'] as String,
        priority: j['priority'] as int,
        tags: List<String>.from(j['tags'] as List),
        starred: j['starred'] as bool,
        comments: j['comments'] as int,
        created: DateTime.parse(j['created'] as String),
        updated: DateTime.parse(j['updated'] as String),
        body: j['body'] as String,
      );

  final int id;
  String title;
  final String author;
  String assignee;
  final String avatar;
  String status;
  int priority;
  List<String> tags;
  bool starred;
  int comments;
  final DateTime created;
  DateTime updated;
  String body;

  /// Lower-cased title, author and tags, so a search key press is a
  /// substring test per word and nothing else.
  late String haystack;
  late String titleKey;

  String get key => 'INB-$id';
  bool get open => status == 'open';

  void reindex() {
    haystack = '${title.toLowerCase()}\n${author.toLowerCase()}\n${tags.join(' ')}';
    titleKey = title.toLowerCase();
  }
}

class Fixture {
  Fixture(this.dir, this.issues);
  final String dir;
  final List<Issue> issues;
}

/// Where `issues.json` lives: `$INBOX_DATA`, `data/` next to the project, or
/// next to the executable.
String findDataDir() {
  final env = Platform.environment['INBOX_DATA'];
  final exe = File(Platform.resolvedExecutable).parent.path;
  final candidates = [
    if (env != null) env,
    'data',
    '$exe/inbox-data',
    '$exe/../../../../../data',
  ];
  for (final c in candidates) {
    if (File('$c/issues.json').existsSync()) return Directory(c).absolute.path;
  }
  throw StateError('issues.json not found; set INBOX_DATA');
}

/// Decoding 7 MB of JSON happens off the UI isolate, as the Flutter docs
/// recommend for large payloads.
Future<Fixture> loadFixture() async {
  final dir = findDataDir();
  final issues = await Isolate.run(() {
    final text = File('$dir/issues.json').readAsStringSync();
    final list = jsonDecode(text) as List;
    return [for (final j in list) Issue.fromJson(j as Map<String, dynamic>)];
  });
  return Fixture(dir, issues);
}
