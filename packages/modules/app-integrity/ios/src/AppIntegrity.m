// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
#import <Foundation/Foundation.h>
#import <Lynx/LynxModule.h>
#import <DeviceCheck/DeviceCheck.h>
#import "AppIntegrity.h"

@implementation AppIntegrity

- (BOOL)isAvailableAsync {
  BOOL available = NO;
  if (@available(iOS 14.0, *)) {
    available = [DCDevice.currentDevice isSupported];
  }
  return available;
}

- (id)integrityTokenAsync:(NSString *)options {
  // DeviceCheck token generation is asynchronous (completion handler);
  // the generated spec returns synchronously, so report support
  // honestly instead of pretending a token was minted.
  NSMutableDictionary *result = [NSMutableDictionary dictionary];
  BOOL supported = NO;
  if (@available(iOS 14.0, *)) {
    supported = [DCDevice.currentDevice isSupported];
  }
  result[@"available"] = @(supported);
  result[@"token"] = @(NO);
  result[@"source"] = @"DeviceCheck";
  result[@"error"] = supported
      ? @"DeviceCheck token delivery is asynchronous (pending native integration)."
      : @"DeviceCheck is not supported on this device/iOS version.";
  return result;
}

- (id)codeHashAsync {
  NSMutableDictionary *result = [NSMutableDictionary dictionary];
  result[@"available"] = @(NO);
  result[@"error"] = @"App signing-certificate SHA-256 requires a packaged IPA (TestFlight/App Store). The debug build is not signed by Apple.";
  result[@"source"] = @"Bundle";
  return result;
}


#pragma mark - LynxModule protocol

+ (NSDictionary<NSString *, NSString *> *)methodLookup {
  return @{
    @"codeHashAsync" : NSStringFromSelector(@selector(codeHashAsync)),
    @"integrityTokenAsync" : NSStringFromSelector(@selector(integrityTokenAsync:)),
    @"isAvailableAsync" : NSStringFromSelector(@selector(isAvailableAsync)),
  };
}
@end
