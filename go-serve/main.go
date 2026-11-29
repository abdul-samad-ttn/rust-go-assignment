package main

import (
	"log"
	"net/http"

	app_constants "github.com/abdul-samad-ttn/rust-go-assignment.git/internal/constants"
	handler "github.com/abdul-samad-ttn/rust-go-assignment.git/internal/handler/routesHandler"
)

func main() {

	router := http.NewServeMux()
	// RegisterRouter
	handler.RegisterRouter(router)

	log.Println("listening on port", app_constants.Port)
	log.Fatal(http.ListenAndServe(app_constants.ServerAddress, router))

}
