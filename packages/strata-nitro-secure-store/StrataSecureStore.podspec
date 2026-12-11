require 'json'

package = JSON.parse(File.read(File.join(__dir__, 'package.json')))

Pod::Spec.new do |s|
  s.name         = 'StrataSecureStore'
  s.version      = package['version']
  s.summary      = package['description']
  s.homepage     = 'https://github.com/elcoosp/lynxpo'
  s.license      = { :type => 'Apache-2.0' }
  s.authors      = 'Strata'
  s.source       = { :path => '.' }
  s.platforms    = { :ios => min_ios_version_supported }

  s.source_files         = ['ios/**/*.{swift,h,m,mm}']
  s.vendored_libraries   = 'ios/vendor/libstrata_m_secure_store.a'
  s.pod_target_xcconfig  = {
    'SWIFT_INCLUDE_PATHS' => '${PODS_TARGET_SRCROOT}/ios/include',
    'HEADER_SEARCH_PATHS' => '${PODS_TARGET_SRCROOT}/ios/include',
  }

  install_modules_dependencies(s)

  load 'nitrogen/generated/ios/StrataSecureStore+autolinking.rb'
  add_nitrogen_files(s)
end
