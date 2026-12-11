// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

#import "HapticsModule.h"
#import <UIKit/UIKit.h>

@implementation HapticsModule

- (void)impact:(NSString *)style {
  @try {
    UIImpactFeedbackStyle s = UIImpactFeedbackStyleLight;
    if ([style isEqualToString:@"medium"]) s = UIImpactFeedbackStyleMedium;
    else if ([style isEqualToString:@"heavy"]) s = UIImpactFeedbackStyleHeavy;
    else if ([style isEqualToString:@"rigid"]) s = UIImpactFeedbackStyleRigid;
    else if ([style isEqualToString:@"soft"]) s = UIImpactFeedbackStyleSoft;
    UIImpactFeedbackGenerator *gen = [[UIImpactFeedbackGenerator alloc] initWithStyle:s];
    [gen impactOccurred];
  } @catch (NSException *e) {
  }
}

- (void)notification:(NSString *)kind {
  @try {
    UINotificationFeedbackType t = UINotificationFeedbackTypeSuccess;
    if ([kind isEqualToString:@"warning"]) t = UINotificationFeedbackTypeWarning;
    else if ([kind isEqualToString:@"error"]) t = UINotificationFeedbackTypeError;
    UINotificationFeedbackGenerator *gen = [[UINotificationFeedbackGenerator alloc] init];
    [gen notificationOccurred:t];
  } @catch (NSException *e) {
  }
}

- (void)selection {
  @try {
    UISelectionFeedbackGenerator *gen = [[UISelectionFeedbackGenerator alloc] init];
    [gen selectionChanged];
  } @catch (NSException *e) {
  }
}

- (id)supportsHaptics {
  // Feedback generators exist since iOS 10; the deployment target is
  // iOS 12+, so haptics are always available where this module loads.
  return @YES;
}


#pragma mark - LynxModule protocol

+ (NSDictionary<NSString *, NSString *> *)methodLookup {
  return @{
    @"impact" : NSStringFromSelector(@selector(impact:)),
    @"notification" : NSStringFromSelector(@selector(notification:)),
    @"selection" : NSStringFromSelector(@selector(selection)),
    @"supportsHaptics" : NSStringFromSelector(@selector(supportsHaptics)),
  };
}
@end
