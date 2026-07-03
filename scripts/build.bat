@echo off

pushd qwerty-learner
call npx yarn@1.22.22 install
call npx yarn@1.22.22 build
popd
rmdir /S /Q webdist\build 2>nul
xcopy qwerty-learner\build webdist\build /E /Y /I
go build -o qwerty-learner-desktop.exe ./...

echo.
echo "qwerty-learner-desktop build success"
