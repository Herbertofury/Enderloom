#!/usr/bin/env python3
"""Generate bounded, deterministic ZIP fixtures with Python's standard library."""
import base64
import io
import json
import zipfile


class NonSeekable(io.BytesIO):
    def seekable(self):
        return False

    def seek(self, *_):
        raise io.UnsupportedOperation("seek")


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def main():
    entries = {
        "empty.txt": b"",
        "nested/": b"",
        "nested/ascii.txt": b"test\x00fixture",
        "nested/雪.txt": "雪🌟".encode(),
        "binary.bin": bytes(range(256)),
        "repeated.bin": b"Enderloom-fixture-" * 128,
    }
    result = []
    for method in (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED):
        for stream in (False, True):
            for comment in (b"", b"ordinary comment", "Unicode comment 雪🌟".encode()):
                for reverse in (False, True):
                    out = NonSeekable() if stream else io.BytesIO()
                    names = list(entries)
                    if reverse:
                        names.reverse()
                    with zipfile.ZipFile(out, "w", compression=method) as archive:
                        archive.comment = comment
                        for name in names:
                            info = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
                            archive.writestr(info, entries[name], compress_type=method)
                    data = out.getvalue()
                    with zipfile.ZipFile(io.BytesIO(data)) as archive:
                        require(archive.testzip() is None, "Python ZIP integrity failure")
                        require(archive.namelist() == names, "Python entry order mismatch")
                        require(all(archive.read(name) == entries[name] for name in names),
                                "Python entry bytes mismatch")
                        require(all(bool(info.flag_bits & 8) == stream for info in archive.infolist()),
                                "Python data descriptor mode mismatch")
                    result.append({
                        "method": method, "stream": stream, "reverse": reverse,
                        "comment_bytes": len(comment),
                        "archive": base64.b64encode(data).decode("ascii"),
                        "entries": [[name, base64.b64encode(entries[name]).decode("ascii")] for name in names],
                    })
    print(json.dumps(result, ensure_ascii=True))


if __name__ == "__main__":
    main()
