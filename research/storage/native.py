"""GCC / x86-64 probes for 0003. The shared library lives in a temporary directory."""
import ctypes as C
import mmap
from pathlib import Path
import random
import subprocess

from model import require


def compile_kernels(folder):
    library = folder / "kernel.so"
    subprocess.run(["gcc", "-std=c11", "-O3", "-fPIC", "-shared", "-Wall", "-Wextra",
                    "-Werror", "-o", library, Path(__file__).with_name("kernel.c")], check=True)
    code = C.CDLL(str(library))
    tests = {"scalar": ("BYTE PTR",), "word": ("QWORD PTR", "imul"),
             "simd": ("pcmpeqb", "pmovmskb", "psadbw")}
    kernels = {}
    for name, instructions in tests.items():
        symbol = "lf_" + name
        assembly = subprocess.check_output(["objdump", "-d", "-Mintel",
                                            "--disassemble=" + symbol, library], text=True)
        require(all(op in assembly for op in instructions), "inspect compiler output for " + name)
        fn = getattr(code, symbol)
        fn.argtypes = C.c_void_p, C.c_size_t, C.POINTER(C.c_uint64)
        fn.restype = C.c_uint64

        def scan(buf, n=None, f=fn):
            p = C.c_uint64()
            size = len(buf) if n is None else n
            addr = C.addressof(C.c_char.from_buffer(buf)) if isinstance(buf, (mmap.mmap, bytearray)) else buf
            return f(addr, size, C.byref(p)), p.value

        kernels[name] = scan
    return kernels


def edges(kernels):
    """End every input exactly at a guard page, including the zero-length case."""
    def examples():
        rng = random.Random(3)
        for n in range(1025):
            yield from (bytes(n), b"\n" * n, (b"\n\x0b" * n)[:n], rng.randbytes(n))
        for byte in range(256):
            for i in range(16):
                data = bytearray([byte] * 16)
                data[i] = 10
                yield bytes(data)
        for mask in range(65536):
            yield bytes(10 if mask >> i & 1 else 11 for i in range(16))

    with mmap.mmap(-1, 2 * mmap.PAGESIZE) as buf:
        end = C.addressof(C.c_char.from_buffer(buf)) + mmap.PAGESIZE
        require(C.CDLL(None).mprotect(C.c_void_p(end), C.c_size_t(mmap.PAGESIZE), 0) == 0,
                "guard page")
        for i, data in enumerate(examples(), 1):
            start = end - len(data)
            if data:
                C.memmove(start, data, len(data))
            expected = data.count(10), (data + b"\n").index(10)
            for scan in kernels.values():
                require(scan(start, len(data)) == expected, f"native mismatch in example {i}")
        require(i == 73732, "missing examples")
