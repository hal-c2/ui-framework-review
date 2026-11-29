.pragma library

// A local file's text. A file written in Ljós's own dialect has no way to
// read a file (NOTES.md, gap G2): `fetch` takes http(s) only, and the
// XMLHttpRequest that reads file: URLs is Qt's, kept for compatibility,
// so it is reached from this classic script, typed by read.d.ts beside it.
// It answers only with QML_XHR_ALLOW_FILE_READ=1 in the environment, as
// Qt's does. The store's files are ASCII (RFC 5322 with encoded parts), so
// the response's text is the file's bytes.
function read(url, done) {
    var x = new XMLHttpRequest();
    x.onreadystatechange = function () {
        if (x.readyState === 4) {
            done(x.status, x.responseText);
        }
    };
    x.open("GET", url);
    x.send();
}

// Writes a file the way Qt's XMLHttpRequest does, with a PUT to a file:
// URL (Qt answers it only with QML_XHR_ALLOW_FILE_WRITE=1). Ljós's
// XMLHttpRequest has no PUT to file: yet (NOTES.md, gap G3), so this
// answers with the status it gets and the caller keeps the file in memory.
function write(url, text, done) {
    var x = new XMLHttpRequest();
    x.onreadystatechange = function () {
        if (x.readyState === 4) {
            done(x.status);
        }
    };
    try {
        x.open("PUT", url);
        x.send(text);
    } catch (e) {
        done(-1);
    }
}
