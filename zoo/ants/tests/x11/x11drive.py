#!/usr/bin/env python3
"""Drives one X11 window for the window tests: finds it by name, moves the pointer into it and
injects button and key events through the XTest extension, or asks it to close with
WM_DELETE_WINDOW. It uses only the Python standard library (`ctypes` over `libX11.so.6` and
`libXtst.so.6`) and the display named by `DISPLAY`; the tests point it at a private `Xvfb`.

One action per invocation:

    x11drive.py probe                    exit 0 when libX11, libXtst, the display and XTEST exist
    x11drive.py find NAME TIMEOUT_S      print "ID X Y W H" of the first viewable window whose
                                         WM_NAME is NAME (absolute position), waiting up to
                                         TIMEOUT_S seconds
    x11drive.py click ID X Y BUTTON      pointer to (X, Y) inside window ID, then press and
                                         release BUTTON (1 left, 3 right)
    x11drive.py key ID KEYSYM            focus window ID with the pointer inside it, then press
                                         and release KEYSYM (an X keysym name: Escape, space, ...)
    x11drive.py close ID                 send WM_DELETE_WINDOW to window ID (a window-manager close)
    x11drive.py state ID                 print the atom names of window ID's _NET_WM_STATE
    x11drive.py capture ID FILE          write window ID's pixels to FILE as rows of 8-bit B, G, R,
                                         X quadruplets (ZPixmap, depth 24) and print "W H"

Exit status 2 with a reason on stderr means "unavailable" (no library, display or XTEST); 1 means
the action failed (for example, no such window before the timeout).
"""
import ctypes
import ctypes.util
import sys
import time
from ctypes import POINTER, Structure, Union, byref, c_char_p, c_int, c_long, c_uint, c_ulong, c_void_p


def unavailable(why):
    sys.stderr.write(f"x11drive: unavailable: {why}\n")
    sys.exit(2)


try:
    X = ctypes.CDLL("libX11.so.6")
    XT = ctypes.CDLL("libXtst.so.6")
except OSError as e:
    unavailable(e)

Window = c_ulong
Atom = c_ulong


class XWindowAttributes(Structure):
    _fields_ = [
        ("x", c_int), ("y", c_int), ("width", c_int), ("height", c_int), ("border_width", c_int),
        ("depth", c_int), ("visual", c_void_p), ("root", Window), ("class_", c_int),
        ("bit_gravity", c_int), ("win_gravity", c_int), ("backing_store", c_int),
        ("backing_planes", c_ulong), ("backing_pixel", c_ulong), ("save_under", c_int),
        ("colormap", c_ulong), ("map_installed", c_int), ("map_state", c_int),
        ("all_event_masks", c_long), ("your_event_mask", c_long),
        ("do_not_propagate_mask", c_long), ("override_redirect", c_int), ("screen", c_void_p),
    ]


class XClientMessageEvent(Structure):
    _fields_ = [
        ("type", c_int), ("serial", c_ulong), ("send_event", c_int), ("display", c_void_p),
        ("window", Window), ("message_type", Atom), ("format", c_int), ("data", c_long * 5),
    ]


class XImage(Structure):
    _fields_ = [
        ("width", c_int), ("height", c_int), ("xoffset", c_int), ("format", c_int),
        ("data", c_void_p), ("byte_order", c_int), ("bitmap_unit", c_int),
        ("bitmap_bit_order", c_int), ("bitmap_pad", c_int), ("depth", c_int),
        ("bytes_per_line", c_int), ("bits_per_pixel", c_int),
    ]


class XEvent(Union):
    _fields_ = [("xclient", XClientMessageEvent), ("pad", c_long * 24)]


X.XOpenDisplay.restype = c_void_p
X.XOpenDisplay.argtypes = [c_char_p]
X.XDefaultRootWindow.restype = Window
X.XDefaultRootWindow.argtypes = [c_void_p]
X.XQueryTree.argtypes = [c_void_p, Window, POINTER(Window), POINTER(Window), POINTER(POINTER(Window)), POINTER(c_uint)]
X.XFetchName.argtypes = [c_void_p, Window, POINTER(c_char_p)]
X.XFree.argtypes = [c_void_p]
X.XGetWindowAttributes.argtypes = [c_void_p, Window, POINTER(XWindowAttributes)]
X.XTranslateCoordinates.argtypes = [c_void_p, Window, Window, c_int, c_int, POINTER(c_int), POINTER(c_int), POINTER(Window)]
X.XWarpPointer.argtypes = [c_void_p, Window, Window, c_int, c_int, c_uint, c_uint, c_int, c_int]
X.XSync.argtypes = [c_void_p, c_int]
X.XStringToKeysym.restype = c_ulong
X.XStringToKeysym.argtypes = [c_char_p]
X.XKeysymToKeycode.restype = ctypes.c_ubyte
X.XKeysymToKeycode.argtypes = [c_void_p, c_ulong]
X.XSetInputFocus.argtypes = [c_void_p, Window, c_int, c_ulong]
X.XGetInputFocus.argtypes = [c_void_p, POINTER(Window), POINTER(c_int)]
X.XInternAtom.restype = Atom
X.XInternAtom.argtypes = [c_void_p, c_char_p, c_int]
X.XGetAtomName.restype = c_void_p
X.XGetAtomName.argtypes = [c_void_p, Atom]
X.XSendEvent.argtypes = [c_void_p, Window, c_int, c_long, POINTER(XEvent)]
X.XGetWindowProperty.argtypes = [c_void_p, Window, Atom, c_long, c_long, c_int, Atom, POINTER(Atom), POINTER(c_int), POINTER(c_ulong), POINTER(c_ulong), POINTER(c_void_p)]
X.XGetImage.restype = POINTER(XImage)
X.XGetImage.argtypes = [c_void_p, Window, c_int, c_int, c_uint, c_uint, c_ulong, c_int]
XT.XTestQueryExtension.argtypes = [c_void_p, POINTER(c_int), POINTER(c_int), POINTER(c_int), POINTER(c_int)]
XT.XTestFakeButtonEvent.argtypes = [c_void_p, c_uint, c_int, c_ulong]
XT.XTestFakeKeyEvent.argtypes = [c_void_p, c_uint, c_int, c_ulong]

IS_VIEWABLE = 2
Z_PIXMAP = 2
ALL_PLANES = 0xFFFFFFFF
CLIENT_MESSAGE = 33
REVERT_TO_PARENT = 2


def open_display():
    dpy = X.XOpenDisplay(None)
    if not dpy:
        unavailable("cannot open the display named by DISPLAY")
    a = [c_int() for _ in range(4)]
    if not XT.XTestQueryExtension(dpy, *[byref(v) for v in a]):
        unavailable("the display has no XTEST extension")
    return dpy


def children(dpy, w):
    root, parent, kids, n = Window(), Window(), POINTER(Window)(), c_uint()
    if not X.XQueryTree(dpy, w, byref(root), byref(parent), byref(kids), byref(n)):
        return []
    out = [kids[i] for i in range(n.value)]
    if kids:
        X.XFree(kids)
    return out


def name_of(dpy, w):
    p = c_char_p()
    if X.XFetchName(dpy, w, byref(p)) and p.value is not None:
        v = p.value.decode("utf-8", "replace")
        X.XFree(p)
        return v
    return None


def find(dpy, name, timeout_s):
    root = X.XDefaultRootWindow(dpy)
    deadline = time.monotonic() + timeout_s
    while True:
        stack = [root]
        while stack:
            w = stack.pop()
            if name_of(dpy, w) == name:
                at = XWindowAttributes()
                X.XGetWindowAttributes(dpy, w, byref(at))
                if at.map_state == IS_VIEWABLE:
                    x, y, child = c_int(), c_int(), Window()
                    X.XTranslateCoordinates(dpy, w, root, 0, 0, byref(x), byref(y), byref(child))
                    return w, x.value, y.value, at.width, at.height
            stack.extend(children(dpy, w))
        if time.monotonic() >= deadline:
            return None
        time.sleep(0.05)


def pointer_into(dpy, w, x, y):
    X.XWarpPointer(dpy, 0, w, 0, 0, 0, 0, x, y)
    X.XSync(dpy, 0)
    time.sleep(0.05)


def main(argv):
    if len(argv) < 2:
        sys.stderr.write(__doc__)
        return 1
    dpy = open_display()
    act = argv[1]
    if act == "probe":
        return 0
    if act == "find":
        r = find(dpy, argv[2], float(argv[3]))
        if r is None:
            sys.stderr.write(f"x11drive: no viewable window named {argv[2]!r}\n")
            return 1
        print(*r)
        return 0
    w = int(argv[2], 0)
    if act == "click":
        x, y, button = int(argv[3]), int(argv[4]), int(argv[5])
        pointer_into(dpy, w, x, y)
        XT.XTestFakeButtonEvent(dpy, button, 1, 0)
        X.XSync(dpy, 0)
        time.sleep(0.02)
        XT.XTestFakeButtonEvent(dpy, button, 0, 0)
        X.XSync(dpy, 0)
        return 0
    if act == "key":
        at = XWindowAttributes()
        X.XGetWindowAttributes(dpy, w, byref(at))
        pointer_into(dpy, w, at.width // 2, at.height // 2)
        focus, revert = Window(), c_int()
        X.XGetInputFocus(dpy, byref(focus), byref(revert))
        if focus.value != w:
            # Let the client see the focus change before the key: a client that gains focus
            # while a key is down may report that key as pressed (winit's synthetic presses).
            X.XSetInputFocus(dpy, w, REVERT_TO_PARENT, 0)
            X.XSync(dpy, 0)
            time.sleep(0.3)
        code = X.XKeysymToKeycode(dpy, X.XStringToKeysym(argv[3].encode()))
        if code == 0:
            sys.stderr.write(f"x11drive: no keycode for keysym {argv[3]!r}\n")
            return 1
        XT.XTestFakeKeyEvent(dpy, code, 1, 0)
        X.XSync(dpy, 0)
        time.sleep(0.02)
        XT.XTestFakeKeyEvent(dpy, code, 0, 0)
        X.XSync(dpy, 0)
        return 0
    if act == "close":
        ev = XEvent()
        ev.xclient.type = CLIENT_MESSAGE
        ev.xclient.window = w
        ev.xclient.message_type = X.XInternAtom(dpy, b"WM_PROTOCOLS", 0)
        ev.xclient.format = 32
        ev.xclient.data[0] = X.XInternAtom(dpy, b"WM_DELETE_WINDOW", 0)
        ev.xclient.data[1] = 0
        X.XSendEvent(dpy, w, 0, 0, byref(ev))
        X.XSync(dpy, 0)
        return 0
    if act == "state":
        prop = X.XInternAtom(dpy, b"_NET_WM_STATE", 0)
        typ, fmt, n, after, data = Atom(), c_int(), c_ulong(), c_ulong(), c_void_p()
        X.XGetWindowProperty(dpy, w, prop, 0, 64, 0, 0, byref(typ), byref(fmt), byref(n), byref(after), byref(data))
        names = []
        if data.value:
            atoms = ctypes.cast(data, POINTER(c_ulong))
            for i in range(n.value):
                p = X.XGetAtomName(dpy, atoms[i])
                names.append(ctypes.string_at(p).decode())
                X.XFree(p)
            X.XFree(data)
        print(*names)
        return 0
    if act == "capture":
        at = XWindowAttributes()
        X.XGetWindowAttributes(dpy, w, byref(at))
        img = X.XGetImage(dpy, w, 0, 0, at.width, at.height, ALL_PLANES, Z_PIXMAP)
        if not img:
            sys.stderr.write("x11drive: XGetImage failed\n")
            return 1
        im = img.contents
        if im.bits_per_pixel != 32:
            sys.stderr.write(f"x11drive: {im.bits_per_pixel} bits per pixel, 32 expected\n")
            return 1
        rows = [ctypes.string_at(im.data + y * im.bytes_per_line, im.width * 4) for y in range(im.height)]
        with open(argv[3], "wb") as f:
            f.write(b"".join(rows))
        print(im.width, im.height)
        X.XFree(im.data)
        X.XFree(img)
        return 0
    sys.stderr.write(f"x11drive: unknown action {act!r}\n")
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
