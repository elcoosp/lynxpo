cmake_minimum_required(VERSION 3.13)
project(strata_location)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

add_library(strata_location SHARED metadata.cpp src/main/cpp/cpp-adapter.cpp)

include(${CMAKE_SOURCE_DIR}/../nitrogen/generated/android/strata_location+autolinking.cmake)

target_compile_options(
  strata_location
  PRIVATE
  -fexceptions
  -frtti
  -fstack-protector-all
  -O2
  -Wall
  -DONANDROID
)
