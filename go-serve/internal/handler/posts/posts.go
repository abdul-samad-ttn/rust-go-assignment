package postsHandler

import (
	"errors"
	"net/http"
	"os"
)

const postsFilePath = "data/posts.json"

var fileNotFoundError = []byte(`{"error": "Data file not found. Please call the Rust /fetch API first."}`)

func PostHandlerCallback(w http.ResponseWriter, r *http.Request) {
	data, err := os.ReadFile(postsFilePath)

	if err != nil {
		if errors.Is(err, os.ErrNotExist) {
			w.Header().Set("Content-Type", "application/json")
			w.WriteHeader(http.StatusNotFound)
			w.Write(fileNotFoundError)
			return
		}
		writeJsonError(w, http.StatusInternalServerError, `{"error": "Failed to read data/posts.json"}`)
		return
	}

	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(http.StatusOK)
	w.Write(data)
}

func writeJsonError(w http.ResponseWriter, code int, body string) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(code)
	w.Write([]byte(body))
}
