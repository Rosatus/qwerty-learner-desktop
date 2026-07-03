FROM node:latest AS web-dist

WORKDIR /webwork

COPY . .
WORKDIR /webwork/qwerty-learner
RUN npx yarn@1.22.22 install
RUN npx yarn@1.22.22 build

FROM golang:latest AS build

WORKDIR /gowork

ARG GOPROXY
ARG CGO_ENABLED=0

COPY . .
COPY --from=web-dist /webwork/qwerty-learner/build webdist

RUN echo $(git rev-parse main) >internal/version/commit

RUN go build -v -o qwerty-learner-desktop ./...

FROM alpine:latest

WORKDIR /app
EXPOSE 9097

ENV PATH=$PATH:/app

COPY --from=build /gowork/qwerty-learner-desktop .

WORKDIR /workspace
