// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
#import "ImageManipulator.h"
#import <Foundation/Foundation.h>

@implementation ImageManipulator

- (id)isAvailableAsync:(NSString *)uri {
  (void)uri;
  return @NO;
}

- (id)manipulateAsync:(NSString *)uri actions:(NSString *)actions saveOptions:(NSString *)saveOptions {
  (void)uri;
  (void)actions;
  (void)saveOptions;
  return @{
    @"available" : @NO,
    @"error" : @"Image manipulation requires native integration (pending).",
  };
}


#pragma mark - LynxModule protocol

+ (NSDictionary<NSString *, NSString *> *)methodLookup {
  return @{
    @"isAvailableAsync" : NSStringFromSelector(@selector(isAvailableAsync:)),
    @"manipulateAsync" : NSStringFromSelector(@selector(manipulateAsync:actions:saveOptions:)),
  };
}
@end
