#!/usr/bin/env bash

cd qwerty-learner
npx yarn@1.22.22 install
npx yarn@1.22.22 build
cd ../
rm -rf webdist/build
cp -r qwerty-learner/build webdist
go build -o qwerty-learner-desktop ./...

echo -e "\nqwerty-learner-desktop build success"
