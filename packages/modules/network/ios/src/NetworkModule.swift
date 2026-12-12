// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation
import SystemConfiguration
import UIKit

/// Swift shim for the network module (integration tranche,
/// replacing the legacy ObjC twin). Registration name stays
/// `NetworkModule` via the `@objc` name; methods mirror the
/// generated `NetworkModuleSpec` protocol ported 1:1 from the ObjC
/// implementation (getifaddrs IPv4 scan + reachability state).
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("NetworkModule") @interface NetworkModule
@objc(NetworkModule)
public final class NetworkModule: NSObject, NetworkModuleSpec {

  @objc public static var name: String { "NetworkModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "getIpAddress": "getIpAddress",
      "getNetworkState": "getNetworkState",
      "getIpAddressAsync": "getIpAddressAsync",
      "getNetworkStateAsync": "getNetworkStateAsync",
      "addListener": "addListener:",
      "removeListeners": "removeListeners:",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getIpAddress() -> String? {
    var interfaces: UnsafeMutablePointer<ifaddrs>?
    guard getifaddrs(&interfaces) == 0, let interfaces else { return nil }
    defer { freeifaddrs(interfaces) }
    var current: UnsafeMutablePointer<ifaddrs>? = interfaces
    while let iface = current {
      defer { current = iface.pointee.ifa_next }
      guard let address = iface.pointee.ifa_addr,
            address.pointee.sa_family == UInt8(AF_INET) else { continue }
      let name = String(cString: iface.pointee.ifa_name)
      if name == "lo0" { continue }
      var buffer = [CChar](repeating: 0, count: Int(INET_ADDRSTRLEN))
      let sockaddr = UnsafeMutableRawPointer(mutating: address)
        .assumingMemoryBound(to: sockaddr_in.self)
      guard inet_ntop(AF_INET, &sockaddr.pointee.sin_addr, &buffer, socklen_t(INET_ADDRSTRLEN)) != nil else {
        continue
      }
      return String(cString: buffer)
    }
    return nil
  }

  @objc public func getNetworkState() -> Any {
    var connected = false
    if let reachability = SCNetworkReachabilityCreateWithName(nil, "www.apple.com") {
      var rawFlags: UInt32 = 0
      if SCNetworkReachabilityGetFlags(reachability, &rawFlags) {
        let flags = SCNetworkReachabilityFlags(rawValue: rawFlags)
        let reachable = flags.contains(.reachable)
        let connectionRequired = flags.contains(.connectionRequired)
        connected = reachable && !connectionRequired
      }
    }
    return [
      "isConnected": connected,
      "isInternetReachable": connected,
      "type": connected ? 1 : 0,
      "isWifiEnabled": connected,
    ]
  }

  @objc public func getIpAddressAsync() -> Any {
    // Legacy twin returned the raw IP string here; the generated spec
    // types this as a record promise. Return the address when known
    // and an empty record otherwise (never fake an address).
    if let address = getIpAddress() {
      return address
    }
    return [String: Any]()
  }

  @objc public func getNetworkStateAsync() -> Any {
    getNetworkState()
  }

  @objc public func addListener(_ eventName: String) {
    // The showcase reads values via the async getters, not native
    // events, so listener registration is a safe no-op here
    // (mirrors the legacy ObjC twin).
  }

  @objc public func removeListeners(_ count: Double) {}
}
