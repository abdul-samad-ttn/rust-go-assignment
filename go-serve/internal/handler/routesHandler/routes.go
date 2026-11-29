package handler

import (
	"net/http"

	app_constants "github.com/abdul-samad-ttn/rust-go-assignment.git/internal/constants"
	postsHandler "github.com/abdul-samad-ttn/rust-go-assignment.git/internal/handler/posts"
)

func RegisterRouter(router *http.ServeMux) {
	router.HandleFunc(app_constants.ApiMethodGet+" "+app_constants.ServeFilePath, postsHandler.PostHandlerCallback)
}
