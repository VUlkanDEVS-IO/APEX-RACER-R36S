cmake_minimum_required(VERSION 3.16)
project(darkz_touchbridge VERSION 0.10.0 LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

add_executable(darkz-touchbridge src/main.cpp)
target_compile_options(darkz-touchbridge PRIVATE -Wall -Wextra -Wpedantic -Wconversion -Wshadow)

include(CTest)
if(BUILD_TESTING)
  add_executable(input_math_test tests/input_math_test.cpp)
  target_compile_options(input_math_test PRIVATE -Wall -Wextra -Wpedantic -Wconversion -Wshadow)
  add_test(NAME input_math_test COMMAND input_math_test)

  add_executable(gesture_test tests/gesture_test.cpp)
  target_compile_options(gesture_test PRIVATE -Wall -Wextra -Wpedantic -Wconversion -Wshadow)
  add_test(NAME gesture_test COMMAND gesture_test)

  add_executable(multitouch_test tests/multitouch_test.cpp)
  target_compile_options(multitouch_test PRIVATE -Wall -Wextra -Wpedantic -Wconversion -Wshadow)
  add_test(NAME multitouch_test COMMAND multitouch_test)

  add_executable(control_router_test tests/control_router_test.cpp)
  target_compile_options(control_router_test PRIVATE -Wall -Wextra -Wpedantic -Wconversion -Wshadow)
  add_test(NAME control_router_test COMMAND control_router_test)
endif()

install(TARGETS darkz-touchbridge RUNTIME DESTINATION bin)
