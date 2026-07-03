package about

import (
	"github.com/Rosatus/qwerty-learner-desktop/internal/version"
	"github.com/no-src/log"
)

const (
	openSourceUrl    = "https://github.com/Rosatus/qwerty-learner-desktop"
	documentationUrl = "https://pkg.go.dev/github.com/Rosatus/qwerty-learner-desktop@" + version.VERSION
	releaseUrl       = "https://github.com/Rosatus/qwerty-learner-desktop/releases"
	dockerImageUrl   = "https://github.com/Rosatus/qwerty-learner-desktop/pkgs/container/qwerty-learner-desktop"
)

// PrintAbout print the program logo and basic info
func PrintAbout() {
	log.Log("Qwerty Learner Desktop distributes qwerty-learner as local desktop and standalone binaries")
	log.Log("Open source repository at: <%s>", openSourceUrl)
	log.Log("Download the latest version at: <%s>", releaseUrl)
	log.Log("The docker image repository address at: <%s>", dockerImageUrl)
	log.Log("Full documentation at: <%s>", documentationUrl)
}
