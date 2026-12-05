// The mail store in memory: folders, conversations, search and highlighting (SPEC §1, §3).
import 'dart:async';
import 'dart:typed_data';

import 'parse.dart';
import 'text.dart';

const folders = ['Inbox', 'Sent', 'Archive', 'Drafts'];

/// Where a message's bytes are: its `.eml` path natively, a view of its folder's mbox on the web.
typedef Source = Object;

class Mail {
  Mail(this._store, this.folder, this.file, this.source, this.head, this.flags, this.subjectIds, this.senderIds);

  final Store _store;
  String folder;

  /// `Inbox/00042.eml`: the key into flags.json.
  final String file;
  final Source source;
  final Head head;
  final Set<String> flags;
  final Int32List subjectIds, senderIds;
  Body? _body;

  /// The ids of the body's words in [_bodyWords], once the body is in the search index.
  Int32List? _bodyIds;
  Vocabulary? _bodyWords;

  /// Read the first time the pane asks, unless the index got there first; on the web a row's snippet
  /// reads it too.
  Body get body => _body ??= parseBody(_store.bytes(source));
  String? _snippet;

  /// The row's line of body text. Where the store reads bodies elsewhere ([Store.request], natively) a body
  /// not read yet is asked for and the line stays empty until it comes ([Store.bodiesRead]); on the web the
  /// bytes are in memory and the body is parsed here.
  String get snippet {
    if (_snippet case final s?) return s;
    if (_body == null && _store.request != null) {
      _store._ask(this);
      return '';
    }
    return _snippet = snippetOf(body.text);
  }

  String get mid => head.mid;
  String get root => head.root;
  DateTime get date => head.date;
  String get sender => head.senderName.isNotEmpty ? head.senderName : head.senderAddr;
  bool get seen => flags.contains('seen');
  bool get flagged => flags.contains('flagged');
}

/// One row of a folder: a conversation with at least one message in it.
class Conversation {
  Conversation(this.id, this.thread, this.here, this.newest, [this.score]);
  final String id;

  /// Every folder's messages, in the order the store read them; [Store.thread] gives them oldest first.
  final List<Mail> thread;
  final List<Mail> here;
  final Mail newest;
  final int? score;

  int get count => thread.length;
  bool get unread => here.any((m) => !m.seen);
  bool get starred => here.any((m) => m.flagged);

  /// Whether a message of the conversation has an attachment, as far as the bodies read so far say:
  /// drawing a row reads no body for its paperclip, and [Store.attachmentsFound] says when bodies read
  /// since have more to tell.
  bool get attachment => thread.any((m) => (m._body?.attachments ?? 0) > 0);
  String get subject => bareSubject(newest.head.subject);
}

/// A set of words, each once; messages keep the ids of their words. The store has one for subjects and
/// senders, and the bodies' words come in segments: one vocabulary per batch of bodies, made where that
/// batch was read (natively, in an isolate), so taking a batch into the index costs the UI isolate no
/// work per word.
class Vocabulary {
  final _ids = <String, int>{};
  final words = <String>[];

  Int32List ids(List<String> ws) {
    final out = <int>{};
    for (final w in ws) {
      out.add(
        _ids.putIfAbsent(w, () {
          words.add(w);
          return words.length - 1;
        }),
      );
    }
    return Int32List.fromList(out.toList());
  }

  /// Which words query word [q] matches, as one flag per word id.
  Uint8List matching(String q, bool last) {
    final out = Uint8List(words.length);
    if (!isCjk(q) && !last) {
      final id = _ids[q];
      if (id != null) out[id] = 1;
      return out;
    }
    for (var i = 0; i < words.length; i++) {
      if (wordMatches(q, words[i], last)) out[i] = 1;
    }
    return out;
  }
}

class Store {
  Store(this.bytes, {this.request});

  /// A loaded message's bytes, from its [Mail.source].
  final Uint8List Function(Source) bytes;

  /// Asks for a message's body to be read elsewhere and [put] into the index, once per message: natively
  /// a row's snippet asks this rather than reading a file on the UI isolate. Null on the web.
  final void Function(Mail)? request;
  final _asked = <Mail>{};
  final _bodiesRead = StreamController<void>.broadcast();
  final vocabulary = Vocabulary();

  /// The bodies' words: [_local] for the bodies read here, then every segment [put] brought.
  final _local = Vocabulary();
  late final _segments = [_local];
  final mails = <Mail>[];
  final _threads = <String, List<Mail>>{};
  final _indexed = Completer<void>();
  final _attachmentsFound = StreamController<void>.broadcast();

  /// Whether every body is in the index, so a search sees them all.
  bool get indexed => _indexed.isCompleted;
  Future<void> get ready => _indexed.future;

  /// An event each time bodies taken into the index have an attachment, so the rows' paperclips, which
  /// count only the bodies already read, can be drawn again. A body a row or the pane read first counts
  /// too: the row may have been drawn before that read, so nothing else would draw it again.
  Stream<void> get attachmentsFound => _attachmentsFound.stream;

  /// An event each time bodies a snippet asked for ([request]) are in, so the rows that showed none
  /// meanwhile can be drawn again.
  Stream<void> get bodiesRead => _bodiesRead.stream;

  void _ask(Mail mail) {
    if (_asked.add(mail)) request!(mail);
  }

  /// Messages whose bodies a [request] asked for and could not get (their files could not be read): asked
  /// for again the next time their rows are drawn.
  void release(Iterable<Mail> mails) => _asked.removeAll(mails);

  /// A message from its headers; [body] when it is at hand already (a saved draft).
  Mail add(String folder, String file, Source source, Head head, Iterable<String> flags, {Body? body}) {
    final mail = Mail(
      this,
      folder,
      file,
      source,
      head,
      {...flags},
      vocabulary.ids(words(head.subject)),
      vocabulary.ids(words('${head.senderName} ${head.senderAddr}')),
    );
    if (body != null) _indexBody(mail, body);
    mails.add(mail);
    _threads.putIfAbsent(mail.root, () => []).add(mail);
    return mail;
  }

  void _indexBody(Mail mail, Body? body) {
    if (body != null) mail._body ??= body;
    mail._bodyIds = _local.ids(words(mail.body.text));
    mail._bodyWords = _local;
  }

  /// Whether [mail]'s body is in the search index.
  bool inIndex(Mail mail) => mail._bodyIds != null;

  /// A segment into the index: the [bodies] of [batch], read elsewhere (natively, in an isolate), with
  /// the [ids] of each one's words in [segment]. Only references change hands here.
  void put(List<Mail> batch, List<Body> bodies, Vocabulary segment, List<Int32List> ids) {
    _segments.add(segment);
    var found = false, asked = false;
    for (var i = 0; i < batch.length; i++) {
      final mail = batch[i];
      final body = mail._body ??= bodies[i];
      asked |= _asked.remove(mail);
      if (mail._bodyIds != null) continue;
      found |= body.attachments > 0;
      mail._bodyIds = ids[i];
      mail._bodyWords = segment;
    }
    if (found) _attachmentsFound.add(null);
    if (asked) _bodiesRead.add(null);
  }

  /// Puts every body not in the index yet into it, [slice] at a time so frames keep coming while it runs
  /// (the list is up before it starts): on the web every body, natively only drafts saved meanwhile.
  Future<void> index({Duration slice = const Duration(milliseconds: 8)}) async {
    final all = [...mails];
    final spent = Stopwatch()..start();
    var found = false;
    for (var i = 0; i < all.length; i++) {
      final mail = all[i];
      if (mail._bodyIds == null) {
        _indexBody(mail, null);
        found |= mail.body.attachments > 0;
      }
      if (spent.elapsed >= slice) {
        if (found) _attachmentsFound.add(null);
        found = false;
        await Future<void>.delayed(Duration.zero);
        spent.reset();
      }
    }
    if (found) _attachmentsFound.add(null);
    _indexed.complete();
  }

  /// Every folder's messages of a conversation, oldest first.
  List<Mail> thread(String root) => [...?_threads[root]]..sort(_byDate);

  static int _byDate(Mail a, Mail b) {
    final c = a.date.compareTo(b.date);
    return c != 0 ? c : a.mid.compareTo(b.mid);
  }

  /// The folder's conversations, newest first, ties by conversation id.
  List<Conversation> conversations(String folder) {
    final rows = <Conversation>[];
    for (final MapEntry(key: id, value: thread) in _threads.entries) {
      final here = [
        for (final m in thread)
          if (m.folder == folder) m,
      ];
      if (here.isEmpty) continue;
      var newest = here.first;
      for (final m in here.skip(1)) {
        if (_byDate(m, newest) > 0) newest = m;
      }
      rows.add(Conversation(id, thread, here, newest));
    }
    rows.sort(_newestFirst);
    return rows;
  }

  static int _newestFirst(Conversation a, Conversation b) {
    final c = b.newest.date.compareTo(a.newest.date);
    return c != 0 ? c : a.id.compareTo(b.id);
  }

  /// The folder's conversations that match [query], best first; the folder itself when it has no words.
  /// Bodies not yet in the index match nothing, so callers wait for [ready].
  List<Conversation> search(String folder, String query) {
    final rows = conversations(folder);
    final q = words(query);
    if (q.isEmpty) return rows;
    final match = [for (var i = 0; i < q.length; i++) vocabulary.matching(q[i], i == q.length - 1)];
    final bodyMatch = {
      for (final segment in _segments) segment: [for (var i = 0; i < q.length; i++) segment.matching(q[i], i == q.length - 1)],
    };
    bool any(Int32List ids, Uint8List m) {
      for (final id in ids) {
        if (m[id] != 0) return true;
      }
      return false;
    }

    int? score(Mail mail) {
      final inBody = bodyMatch[mail._bodyWords];
      var total = 0;
      for (var k = 0; k < match.length; k++) {
        final m = match[k];
        final best = any(mail.subjectIds, m)
            ? 4
            : any(mail.senderIds, m)
            ? 2
            : inBody != null && any(mail._bodyIds!, inBody[k])
            ? 1
            : 0;
        if (best == 0) return null;
        total += best;
      }
      return total;
    }

    final hits = <Conversation>[];
    for (final r in rows) {
      int? best;
      for (final m in r.here) {
        final s = score(m);
        if (s != null && (best == null || s > best)) best = s;
      }
      if (best != null) hits.add(Conversation(r.id, r.thread, r.here, r.newest, best));
    }
    // Ties keep the newest-first order.
    final order = {for (var i = 0; i < hits.length; i++) hits[i]: i};
    hits.sort((a, b) {
      final c = b.score!.compareTo(a.score!);
      return c != 0 ? c : order[a]!.compareTo(order[b]!);
    });
    return hits;
  }

  int unread(String folder) => mails.where((m) => m.folder == folder && !m.seen).length;
  int count(String folder) => mails.where((m) => m.folder == folder).length;
}

/// [start, end) ranges of [text], in UTF-16 code units, that a search for [query] highlights: the whole
/// word, or the typed prefix of the last query word, or a Japanese query's substring.
List<(int, int)> marks(String text, String query) {
  final q = words(query);
  if (q.isEmpty) return const [];
  final out = <(int, int)>[];
  for (final (start, end, w) in spans(text)) {
    for (var i = 0; i < q.length; i++) {
      final last = i == q.length - 1;
      if (!wordMatches(q[i], w, last)) continue;
      if (isCjk(q[i])) {
        final k = w.indexOf(q[i]);
        out.add((start + k, start + k + q[i].length));
      } else {
        out.add(last ? (start, start + q[i].length) : (start, end));
      }
      break;
    }
  }
  return out;
}
