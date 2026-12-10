package main

import (
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
)

func TestSplitArgsKeepsQuotes(t *testing.T) {
	got, err := splitArgs(`"https://example.com/a b" plain 'single quoted' ""`)
	if err != nil {
		t.Fatal(err)
	}
	want := []string{"https://example.com/a b", "plain", "single quoted", ""}
	if len(got) != len(want) {
		t.Fatalf("got %#v, want %#v", got, want)
	}
	for i := range want {
		if got[i] != want[i] {
			t.Fatalf("arg %d = %q, want %q", i, got[i], want[i])
		}
	}
}

func TestSplitArgsRejectsUnterminatedQuote(t *testing.T) {
	if _, err := splitArgs(`"unfinished`); err == nil {
		t.Fatal("unterminated quote was accepted")
	}
}

func TestFetchURLEchoesBodyAndFailsOnHTTPError(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("User-Agent") != userAgent {
			t.Errorf("User-Agent = %q", r.Header.Get("User-Agent"))
		}
		if r.URL.Path == "/missing" {
			http.Error(w, "missing", http.StatusNotFound)
			return
		}
		_, _ = w.Write([]byte("hello\n"))
	}))
	defer server.Close()

	body, code := fetchURL(server.Client(), server.URL)
	if code != 0 || body != "hello\n" {
		t.Fatalf("fetch = %q, %d", body, code)
	}

	body, code = fetchURL(server.Client(), server.URL+"/missing")
	if code != 1 || !strings.Contains(body, "missing") {
		t.Fatalf("404 fetch = %q, %d", body, code)
	}
}

func TestFetchLatestPrintsVersionAndPage(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		_, _ = w.Write([]byte(`{"tag_name":"v2.5.1","html_url":"https://github.com/NuengCoder/ntc/releases/tag/v2.5.1"}`))
	}))
	defer server.Close()

	body, code := fetchLatestFrom(server.Client(), server.URL)
	if code != 0 {
		t.Fatalf("exit code = %d", code)
	}
	if !strings.Contains(body, "ntc latest: v2.5.1") {
		t.Fatalf("missing version: %q", body)
	}
	if !strings.Contains(body, "https://github.com/NuengCoder/ntc/releases/tag/v2.5.1") {
		t.Fatalf("missing release page: %q", body)
	}
}

func TestNormalizeURL(t *testing.T) {
	got, err := normalizeURL("example.com/path")
	if err != nil || got != "https://example.com/path" {
		t.Fatalf("normalizeURL = %q, %v", got, err)
	}
	if _, err := normalizeURL("ftp://example.com"); err == nil {
		t.Fatal("ftp URL was accepted")
	}
}
