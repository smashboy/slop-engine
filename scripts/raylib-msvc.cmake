# Avoid the MSVC program database mismatch seen with /Zi on the local
# Build Tools installation. The Rust build retains its normal debug settings.
set(CMAKE_C_FLAGS_DEBUG "/Od /Ob0 /RTC1" CACHE STRING "" FORCE)
set(CMAKE_CXX_FLAGS_DEBUG "/Od /Ob0 /RTC1" CACHE STRING "" FORCE)
set(CMAKE_EXE_LINKER_FLAGS_DEBUG "/INCREMENTAL:NO" CACHE STRING "" FORCE)
set(CMAKE_SHARED_LINKER_FLAGS_DEBUG "/INCREMENTAL:NO" CACHE STRING "" FORCE)
