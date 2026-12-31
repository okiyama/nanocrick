"""The evidence value of rules version 10, written with the hash of the standard library (front-of-path-design.md section 4).

value(record) is the value that a good AUTH_DECIDE or AUTH_RECORD with these bytes carries."""
import hashlib
import hmac
import struct

KEY = b'nanocrick card year evidence key'
LABEL = {'card': b'CARD\0\0\0\0', 'online': b'ONLINE\0\0'}
ONLINE = 6                                                  # the entry mode of an online checkout


def message(mode, evidence, account_slot, approval_slot, merchant, amount, second=0, counter=0, label=None):
    """The 40 bytes under the key."""
    return struct.pack('<8sBBHIIIqQ', LABEL[label or ('online' if mode == ONLINE else 'card')], mode, evidence, counter,
                       account_slot, approval_slot, merchant, amount, second)


def tag(msg, key=KEY):
    return hmac.new(key, msg, hashlib.sha256).digest()[:8]


def value(rec):
    amount, second = struct.unpack_from('<qQ', rec, 24)
    account, approval, merchant = struct.unpack_from('<III', rec, 64)
    mode, evidence, counter = struct.unpack_from('<BBH', rec, 84)
    return tag(message(mode, evidence, account, approval, merchant, amount, second, counter))
