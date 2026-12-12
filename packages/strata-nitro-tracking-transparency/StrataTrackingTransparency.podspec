require 'json'

package = JSON.parse(File.read(File.join(__dir__, 'package.json')))

Pod::Spec.new do |s|
  s.name         = 'StrataTrackingTransparency'
  s.version      = package['version']
  s.summary      = package['description']
  s.homepage     = 'https://github.com/elcoosp/lynxpo'
  s.license      = { :type => 'Apache-2.0' }
  s.authors      = 'Strata'
  s.source       = { :path => '.' }
  s.platforms    = { :ios => min_ios_version_supported }

  s.source_files = ['ios/**/*.{swift,h,m,mm}']

  install_modules_dependencies(s)

  load 'nitrogen/generated/ios/StrataTrackingTransparency+autolinking.rb'
  add_nitrogen_files(s)
end
