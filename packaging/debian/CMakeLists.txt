cmake_minimum_required(VERSION 3.20)
project(ScreensaverWulfPackaging VERSION 0.1.0 LANGUAGES NONE)

if(NOT EXISTS "${SCREENSAVERWULF_BINARY}" OR NOT DEB_ARCH MATCHES "^[a-z0-9]+$")
  message(FATAL_ERROR "Supply SCREENSAVERWULF_BINARY and the Debian DEB_ARCH")
endif()


install(PROGRAMS "${SCREENSAVERWULF_BINARY}" DESTINATION bin RENAME screensaverwulf)
install(FILES ../../LICENSE DESTINATION share/doc/screensaverwulf RENAME copyright)
set(CPACK_GENERATOR DEB)
set(CPACK_PACKAGING_INSTALL_PREFIX /usr)
set(CPACK_PACKAGE_NAME screensaverwulf)
set(CPACK_PACKAGE_DESCRIPTION_SUMMARY "NeowulF animated screen saver")
set(CPACK_PACKAGE_CONTACT "ScreensaverWulf maintainers <https://github.com/n-e-o-w-u-l-f/ScreensaverWulf>")
set(CPACK_DEBIAN_PACKAGE_ARCHITECTURE "${DEB_ARCH}")
set(CPACK_DEBIAN_PACKAGE_SHLIBDEPS ON)
set(CPACK_DEBIAN_FILE_NAME DEB-DEFAULT)
include(CPack)
