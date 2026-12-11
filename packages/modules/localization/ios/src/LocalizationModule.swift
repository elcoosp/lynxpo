// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.

import Foundation

/// Swift shim for the localization module (integration tranche,
/// replacing the legacy ObjC twin). Ported 1:1: per-language locale
/// entries (measurement system via `usesMetricSystem`, as legacy)
/// and the current calendar entry with its BCP 47 calendar mapping.
/// Registration name stays `LocalizationModule` via `@objc`.
// Autolink registration marker (cocoapods-lynx-library scans sources for this declaration):
// @LynxNativeModule("LocalizationModule") @interface LocalizationModule
@objc(LocalizationModule)
public final class LocalizationModule: NSObject, LocalizationModuleSpec {

  @objc public static var name: String { "LocalizationModule" }

  @objc public static var methodLookup: [String: String] {
    [
      "getLocales": "getLocales",
      "getCalendars": "getCalendars",
    ]
  }

  @objc public override init() {
    super.init()
  }

  @objc public required init(param: Any) {
    super.init()
  }
  @objc public func getLocales() -> Any {
    let userSettingsLocale = Locale.current as NSLocale
    let preferred = NSLocale.preferredLanguages.isEmpty
      ? [userSettingsLocale.localeIdentifier]
      : NSLocale.preferredLanguages
    return preferred.map { languageTag -> [String: Any] in
      let languageLocale = NSLocale(localeIdentifier: languageTag) as NSLocale
      return [
        "languageTag": languageTag,
        "languageCode": Self.localeValue(languageLocale, .languageCode),
        "languageScriptCode": Self.localeValue(languageLocale, .scriptCode),
        "languageRegionCode": Self.localeValue(languageLocale, .countryCode),
        "regionCode": Self.localeValue(userSettingsLocale, .countryCode),
        "textDirection": NSLocale.characterDirection(forLanguage: languageTag) == .rightToLeft
          ? "rtl" : "ltr",
        "decimalSeparator": Self.localeValue(userSettingsLocale, .decimalSeparator),
        "digitGroupingSeparator": Self.localeValue(userSettingsLocale, .groupingSeparator),
        "measurementSystem": userSettingsLocale.usesMetricSystem ? "metric" : "us",
        "currencyCode": Self.localeValue(userSettingsLocale, .currencyCode),
        "currencySymbol": Self.localeValue(userSettingsLocale, .currencySymbol),
        "languageCurrencyCode": Self.localeValue(languageLocale, .currencyCode),
        "languageCurrencySymbol": Self.localeValue(languageLocale, .currencySymbol),
        "temperatureUnit": Self.temperatureUnit ?? NSNull(),
      ]
    }
  }

  private static func localeValue(_ locale: NSLocale, _ key: NSLocale.Key) -> Any {
    locale.object(forKey: key) as? String ?? NSNull()
  }

  @objc public func getCalendars() -> Any {
    let calendar = Calendar.current
    return [[
      "calendar": Self.unicodeCalendarIdentifier(calendar),
      "timeZone": calendar.timeZone.identifier,
      "uses24hourClock": Self.uses24HourClock,
      "firstWeekday": calendar.firstWeekday,
    ]] as [[String: Any]]
  }

  private static func unicodeCalendarIdentifier(_ calendar: Calendar) -> String {
    // Maps iOS calendar identifiers to BCP 47 calendar types (per Expo).
    switch calendar.identifier {
    case .buddhist:
      return "buddhist"
    case .chinese:
      return "chinese"
    case .coptic:
      return "coptic"
    case .ethiopicAmeteAlem:
      return "ethioaa"
    case .ethiopicAmeteMihret:
      return "ethiopic"
    case .gregorian:
      return "gregory"
    case .hebrew:
      return "hebrew"
    case .indian:
      return "indian"
    case .islamic:
      return "islamic"
    case .islamicCivil:
      return "islamic-civil"
    case .islamicTabular:
      return "islamic-tbla"
    case .islamicUmmAlQura:
      return "islamic-umalqura"
    case .japanese:
      return "japanese"
    case .persian:
      return "persian"
    case .republicOfChina:
      return "roc"
    default:
      return "iso8601"
    }
  }

  private static var temperatureUnit: String? {
    let formatter = MeasurementFormatter()
    formatter.locale = NSLocale.current
    let temperature = Measurement(value: 0, unit: UnitTemperature.celsius)
    let formatted = formatter.string(from: temperature)
    guard let last = formatted.last else { return nil }
    return last == "F" ? "fahrenheit" : "celsius"
  }

  private static var uses24HourClock: Bool {
    guard let format = DateFormatter.dateFormat(
      fromTemplate: "j", options: 0, locale: NSLocale.current) else {
      return false
    }
    return !format.contains("a")
  }
}
