import StrataSecureStoreCore

func check(_ condition: Bool, _ name: String) -> Int {
  if condition {
    print("PASS \(name)")
    return 0
  }
  print("FAIL \(name)")
  return 1
}

var failures = 0

failures += check(strata_secure_store_self_test() == 0, "selfTest")

var key = [UInt8](repeating: 7, count: 32)
let plaintext = Array("hello swift".utf8)
let aad = Array("item-1".utf8)

var sealed = StrataBuffer(ptr: nil, len: 0, capacity: 0)
let sealStatus = key.withUnsafeBufferPointer { keyBuf in
  plaintext.withUnsafeBufferPointer { ptBuf in
    aad.withUnsafeBufferPointer { aadBuf in
      strata_secure_store_seal(
        keyBuf.baseAddress, UInt(keyBuf.count),
        ptBuf.baseAddress, UInt(ptBuf.count),
        aadBuf.baseAddress, UInt(aadBuf.count),
        &sealed)
    }
  }
}
failures += check(sealStatus == 0 && sealed.len > 0, "seal status=\(sealStatus)")

let envelope = Array(UnsafeBufferPointer(start: sealed.ptr, count: Int(sealed.len)))

var opened = StrataBuffer(ptr: nil, len: 0, capacity: 0)
let openStatus = key.withUnsafeBufferPointer { keyBuf in
  envelope.withUnsafeBufferPointer { envBuf in
    aad.withUnsafeBufferPointer { aadBuf in
      strata_secure_store_open(
        keyBuf.baseAddress, UInt(keyBuf.count),
        envBuf.baseAddress, UInt(envBuf.count),
        aadBuf.baseAddress, UInt(aadBuf.count),
        &opened)
    }
  }
}
let openedBytes = Array(UnsafeBufferPointer(start: opened.ptr, count: Int(opened.len)))
failures += check(openStatus == 0 && openedBytes == plaintext, "seal/open roundtrip")

var wrongKey = [UInt8](repeating: 8, count: 32)
var bad = StrataBuffer(ptr: nil, len: 0, capacity: 0)
let wrongStatus = wrongKey.withUnsafeBufferPointer { keyBuf in
  envelope.withUnsafeBufferPointer { envBuf in
    aad.withUnsafeBufferPointer { aadBuf in
      strata_secure_store_open(
        keyBuf.baseAddress, UInt(keyBuf.count),
        envBuf.baseAddress, UInt(envBuf.count),
        aadBuf.baseAddress, UInt(aadBuf.count),
        &bad)
    }
  }
}
failures += check(wrongStatus != 0, "wrong key rejected (status=\(wrongStatus))")

strata_secure_store_buffer_free(sealed)
strata_secure_store_buffer_free(opened)
strata_secure_store_buffer_free(bad)

print(failures == 0 ? "ALL PASS (swift)" : "FAILURES: \(failures)")
if failures != 0 {
  exit(1)
}
