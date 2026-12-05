// A message file whose reader blocks until the test lets it go: a named pipe in the file's place, with the
// file's bytes kept in the test. The test isolate holds the pipe open for reading and writing. On Linux that
// open never waits for another end, and while it is open a reader's open does not wait either and the bytes
// written stay in the pipe; the reader's read waits for the end of the data, which comes when the test closes
// its end. No other process is involved, so nothing outlives the test.
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';

/// Null where the hold works (Linux: a pipe opened for reading and writing does not block, and
/// `/proc/self/fd` shows who has it open); else why the tests that need it are skipped.
final String? heldFileSkip = Platform.isLinux
    ? null
    : 'holds a file with a named pipe opened for reading and writing and watches /proc/self/fd: Linux only';

final class HeldFile {
  HeldFile._(this.path, this._real, this._bytes);

  final String path;

  /// [path] with its links resolved, as `/proc/self/fd` names it.
  final String _real;
  final Uint8List _bytes;
  RandomAccessFile? _pipe;
  var _written = false;

  /// [path]'s file, replaced by a pipe whose readers block until [release]. The teardown that puts the
  /// file back is registered before the pipe exists, so it runs however the test ends.
  static HeldFile hold(String path) {
    final bytes = File(path).readAsBytesSync();
    // At most one atomic pipe write, so writing it never waits for a reader to drain the pipe.
    expect(bytes.length, lessThanOrEqualTo(4096), reason: 'a held file fits the pipe');
    final held = HeldFile._(path, File(path).resolveSymbolicLinksSync(), bytes);
    addTearDown(held.restore);
    File(path).deleteSync();
    final mkfifo = Process.runSync('mkfifo', [path]);
    expect(mkfifo.exitCode, 0, reason: 'mkfifo $path: ${mkfifo.stderr}');
    // FileMode.write opens it for reading and writing (O_RDWR): it returns at once.
    held._pipe = File(path).openSync(mode: FileMode.write);
    return held;
  }

  /// How many of this process's descriptors other than the test's own have the pipe open.
  int get readers {
    if (_pipe == null) return 0;
    var n = 0;
    for (final fd in Directory('/proc/self/fd').listSync(followLinks: false)) {
      try {
        if (Link(fd.path).targetSync() == _real) n++;
      } on FileSystemException {
        // Closed while listed.
      }
    }
    return n - 1;
  }

  /// Until a reader has the pipe open, failing the test if none has within [within].
  Future<void> opened({Duration within = const Duration(seconds: 10)}) async {
    final deadline = DateTime.now().add(within);
    while (readers == 0) {
      if (!DateTime.now().isBefore(deadline)) {
        fail('nothing opened $path within ${within.inMilliseconds} ms: the read it holds never started');
      }
      await Future<void>.delayed(const Duration(milliseconds: 10));
    }
  }

  /// Lets the reader go: the bytes into the pipe, then, once a reader has the pipe open ([opened]), the file
  /// back in its place and the test's end closed, so that reader reads the bytes and their end. If no reader
  /// comes, the test fails and its teardown puts the file back all the same.
  Future<void> release({Duration within = const Duration(seconds: 10)}) async {
    _write();
    await opened(within: within);
    restore();
  }

  /// Puts the file back, whatever happened: a reader that has the pipe open gets the bytes and their end,
  /// and one that opens [path] afterwards opens the file itself, not the pipe. Idempotent.
  void restore() {
    final pipe = _pipe;
    if (pipe == null) return;
    _write();
    // The file replaces the pipe in one rename, before the test's end closes: a reader that looks the path
    // up after the rename opens the file, and one that found the pipe opens it with the test's end there,
    // unless its open falls between the rename and the close.
    final back = File('$path.back')..writeAsBytesSync(_bytes);
    back.renameSync(path);
    _pipe = null;
    pipe.closeSync();
  }

  void _write() {
    if (_written) return;
    _written = true;
    _pipe!.writeFromSync(_bytes);
  }
}
