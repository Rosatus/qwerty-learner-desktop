package main

import (
	"github.com/Rosatus/qwerty-learner-desktop/internal/about"
	"github.com/Rosatus/qwerty-learner-desktop/internal/version"
	"github.com/Rosatus/qwerty-learner-desktop/webdist"
	"github.com/no-src/fserver"
	"github.com/no-src/log"
)

func main() {
	defer log.Close()

	exit, port := fserver.InitFlag(func() {
		version.PrintVersion("qwerty-learner-desktop")
	}, about.PrintAbout)

	if exit {
		return
	}
	fserver.Run(port, "/build", webdist.WebDist)
}
