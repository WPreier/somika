#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).
"""Prüft die Import-Tabelle von somika.exe (ab 0.4.0, Audit M4-B1, cra/02 R-02).

Windows sucht DLLs, die beim Start über die Import-Tabelle geladen werden und nicht in der
festen Systemliste (KnownDLLs) stehen, zuerst im Ordner der exe. Eine portable exe liegt oft in
einem Ordner, in den andere schreiben können (Downloads, USB-Stick). Deshalb:

* beim Start nur Bibliotheken aus ERLAUBT (KnownDLLs, API-Sets, Common Controls über das
  Manifest aus WinSxS);
* alle anderen verzögert (``/DELAYLOAD``), damit sie erst nach
  ``SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)`` geladen werden;
* ``DependentLoadFlags`` = 0x800 (``LOAD_LIBRARY_SEARCH_SYSTEM32``).

Aufruf: python3 ci/importe.py somika.exe [...]; Rückgabe 1 bei einem Verstoß. Nur Standardbibliothek.
"""
import struct
import sys

# KnownDLLs von Windows 11 (HKLM\\SYSTEM\\CurrentControlSet\\Control\\Session Manager\\KnownDLLs)
# und ntdll; comctl32 kommt über das Manifest (Common Controls 6) aus WinSxS.
ERLAUBT = {
    "kernel32.dll", "ntdll.dll", "user32.dll", "gdi32.dll", "ole32.dll", "oleaut32.dll",
    "combase.dll", "advapi32.dll", "shell32.dll", "shlwapi.dll", "shcore.dll", "sechost.dll",
    "rpcrt4.dll", "comdlg32.dll", "imm32.dll", "msctf.dll", "psapi.dll", "setupapi.dll",
    "comctl32.dll",
}
VERZOEGERT_MINDESTENS = {
    "mf.dll", "mfplat.dll", "mfreadwrite.dll", "propsys.dll", "dwmapi.dll", "uxtheme.dll",
    "bcryptprimitives.dll",
}
LADEFLAGS = 0x800


def lesen(pfad):
    d = open(pfad, "rb").read()
    pe = struct.unpack_from("<I", d, 0x3C)[0]
    if d[pe:pe + 4] != b"PE\0\0":
        raise ValueError("keine PE-Datei")
    nsec = struct.unpack_from("<H", d, pe + 6)[0]
    opt = pe + 24
    p64 = struct.unpack_from("<H", d, opt)[0] == 0x20B
    ddoff = opt + (112 if p64 else 96)
    dirs = [struct.unpack_from("<II", d, ddoff + 8 * i) for i in range(16)]
    sec = opt + struct.unpack_from("<H", d, pe + 20)[0]
    secs = [struct.unpack_from("<8sIIII", d, sec + 40 * i) for i in range(nsec)]

    def off(rva):
        for _, vs, va, rs, ro in secs:
            if va <= rva < va + max(vs, rs):
                return rva - va + ro
        raise ValueError(f"RVA {rva:#x} außerhalb")

    def text(rva):
        o = off(rva)
        return d[o:d.index(b"\0", o)].decode("ascii").lower()

    def liste(eintrag, groesse, feld):
        namen, rva = [], dirs[eintrag][0]
        while rva:
            name = struct.unpack_from("<I", d, off(rva) + feld)[0]
            if name == 0:
                break
            namen.append(text(name))
            rva += groesse
        return namen

    statisch = liste(1, 20, 12)
    verzoegert = liste(13, 32, 4)
    lc = off(dirs[10][0])
    # IMAGE_LOAD_CONFIG_DIRECTORY: DependentLoadFlags (WORD) bei 0x4E (64 Bit) bzw. 0x36 (32 Bit)
    feld = 0x4E if p64 else 0x36
    groesse = struct.unpack_from("<I", d, lc)[0]
    flags = struct.unpack_from("<H", d, lc + feld)[0] if groesse >= feld + 2 else 0
    return statisch, verzoegert, flags


def pruefen(pfad):
    statisch, verzoegert, flags = lesen(pfad)
    fehler = []
    fremd = sorted({n for n in statisch if n not in ERLAUBT and not n.startswith(("api-ms-", "ext-ms-"))})
    if fremd:
        fehler.append("beim Start geladen, aber nicht in KnownDLLs: " + ", ".join(fremd))
    fehlt = sorted(VERZOEGERT_MINDESTENS - set(verzoegert))
    if fehlt:
        fehler.append("nicht verzögert geladen: " + ", ".join(fehlt))
    if flags != LADEFLAGS:
        fehler.append(f"DependentLoadFlags {flags:#x} statt {LADEFLAGS:#x}")
    print(f"{pfad}: beim Start {', '.join(sorted(set(statisch)))}; verzögert {', '.join(sorted(set(verzoegert))) or '-'}; DependentLoadFlags {flags:#x}")
    for f in fehler:
        print(f"  FEHLER: {f}")
    return not fehler


if __name__ == "__main__":
    ok = all([pruefen(p) for p in sys.argv[1:]]) and len(sys.argv) > 1
    sys.exit(0 if ok else 1)
