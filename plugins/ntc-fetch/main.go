// ntc-fetch is a small ntc plugin that fetches a URL as text.
//
// Bare `fetch` asks GitHub for the latest NuengCoder/ntc release. The plugin
// speaks the ntc plugin protocol: one JSON-RPC 2.0 request on stdin and one
// response line on stdout.
package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"strings"
	"time"
)

const (
	latestReleaseURL = "https://api.github.com/repos/NuengCoder/ntc/releases/latest"
	userAgent        = "ntc-fetch/0.1"
	requestTimeout   = 30 * time.Second
	maxResponseBody  = 2 << 20 // Keep the JSON-RPC response below ntc's 4 MiB cap.
)

type rpcRequest struct {
	JSONRPC string          `json:"jsonrpc"`
	ID      json.RawMessage `json:"id"`
	Method  string          `json:"method"`
	Params  parameters      `json:"params"`
}

type parameters struct {
	Command string `json:"command"`
	Args    string `json:"args"`
}

type rpcResponse struct {
	JSONRPC string          `json:"jsonrpc"`
	ID      json.RawMessage `json:"id"`
	Result  *commandResult  `json:"result,omitempty"`
	Error   *rpcError       `json:"error,omitempty"`
}

type commandResult struct {
	ExitCode int    `json:"exit_code"`
	Stdout   string `json:"stdout"`
	Effects  []any  `json:"effects"`
}

type rpcError struct {
	Code    int    `json:"code"`
	Message string `json:"message"`
}

type releaseInfo struct {
	TagName string `json:"tag_name"`
	HTMLURL string `json:"html_url"`
}

func main() {
	var request rpcRequest
	if err := json.NewDecoder(os.Stdin).Decode(&request); err != nil {
		writeResponse(rpcResponse{
			JSONRPC: "2.0",
			ID:      json.RawMessage("null"),
			Error:   &rpcError{Code: -32700, Message: "invalid request: " + err.Error()},
		})
		return
	}

	id := request.ID
	if len(id) == 0 {
		id = json.RawMessage("null")
	}
	if request.JSONRPC != "2.0" || request.Method != "command/run" {
		writeResponse(rpcResponse{
			JSONRPC: "2.0",
			ID:      id,
			Error:   &rpcError{Code: -32601, Message: "unsupported method " + request.Method},
		})
		return
	}

	client := &http.Client{Timeout: requestTimeout}
	stdout, exitCode := execute(client, request.Params)
	writeResponse(rpcResponse{
		JSONRPC: "2.0",
		ID:      id,
		Result: &commandResult{
			ExitCode: exitCode,
			Stdout:   stdout,
			Effects:  []any{},
		},
	})
}

func writeResponse(response rpcResponse) {
	encoder := json.NewEncoder(os.Stdout)
	encoder.SetEscapeHTML(false)
	if err := encoder.Encode(response); err != nil {
		fmt.Fprintln(os.Stderr, "ntc-fetch: cannot write response:", err)
	}
}

func execute(client *http.Client, params parameters) (string, int) {
	switch strings.ToLower(params.Command) {
	case "fetch":
		return runFetch(client, params.Args)
	default:
		fmt.Fprintf(os.Stderr, "ntc-fetch: unknown command %q\n", params.Command)
		return "", 2
	}
}

func runFetch(client *http.Client, rawArgs string) (string, int) {
	args, err := splitArgs(rawArgs)
	if err != nil {
		fmt.Fprintln(os.Stderr, "ntc-fetch:", err)
		return "", 2
	}
	if len(args) == 0 {
		return fetchLatest(client)
	}
	if len(args) != 1 {
		fmt.Fprintln(os.Stderr, "ntc-fetch: usage: fetch [url]")
		return "", 2
	}
	return fetchURL(client, args[0])
}

// fetchLatest prints the latest published ntc release and its GitHub page.
func fetchLatest(client *http.Client) (string, int) {
	return fetchLatestFrom(client, latestReleaseURL)
}

func fetchLatestFrom(client *http.Client, endpoint string) (string, int) {
	body, status, err := get(client, endpoint, "application/vnd.github+json")
	if err != nil {
		fmt.Fprintln(os.Stderr, "ntc-fetch:", err)
		return "", 1
	}
	if status != http.StatusOK {
		fmt.Fprintf(os.Stderr, "ntc-fetch: GitHub returned HTTP %d\n", status)
		return "", 1
	}

	var release releaseInfo
	if err := json.Unmarshal([]byte(body), &release); err != nil {
		fmt.Fprintln(os.Stderr, "ntc-fetch: cannot parse the GitHub release:", err)
		return "", 1
	}
	tag := strings.TrimSpace(release.TagName)
	if tag == "" {
		fmt.Fprintln(os.Stderr, "ntc-fetch: GitHub release has no tag_name")
		return "", 1
	}
	if !strings.HasPrefix(tag, "v") {
		tag = "v" + tag
	}
	page := strings.TrimSpace(release.HTMLURL)
	if page == "" {
		page = "https://github.com/NuengCoder/ntc/releases/tag/" + tag
	}
	return fmt.Sprintf("ntc latest: %s\n%s\n", tag, page), 0
}

// fetchURL GETs a URL and returns the response body as text. A non-2xx status
// is reported on stderr and becomes exit code 1, while any body is still
// returned so error pages remain visible.
func fetchURL(client *http.Client, rawURL string) (string, int) {
	target, err := normalizeURL(rawURL)
	if err != nil {
		fmt.Fprintln(os.Stderr, "ntc-fetch:", err)
		return "", 2
	}
	body, status, err := get(client, target, "text/plain, text/*;q=0.9, */*;q=0.8")
	if err != nil {
		fmt.Fprintln(os.Stderr, "ntc-fetch:", err)
		return "", 1
	}
	if status < 200 || status >= 300 {
		fmt.Fprintf(os.Stderr, "ntc-fetch: HTTP %d for %s\n", status, target)
		return body, 1
	}
	return body, 0
}

func normalizeURL(raw string) (string, error) {
	raw = strings.TrimSpace(raw)
	if raw == "" {
		return "", errors.New("empty URL")
	}
	if !strings.Contains(raw, "://") {
		raw = "https://" + raw
	}
	parsed, err := url.Parse(raw)
	if err != nil {
		return "", fmt.Errorf("invalid URL: %w", err)
	}
	if parsed.Scheme != "http" && parsed.Scheme != "https" {
		return "", fmt.Errorf("unsupported URL scheme %q (use http or https)", parsed.Scheme)
	}
	if parsed.Host == "" {
		return "", errors.New("URL has no host")
	}
	return parsed.String(), nil
}

func get(client *http.Client, target, accept string) (string, int, error) {
	request, err := http.NewRequest(http.MethodGet, target, nil)
	if err != nil {
		return "", 0, fmt.Errorf("cannot build request: %w", err)
	}
	request.Header.Set("User-Agent", userAgent)
	request.Header.Set("Accept", accept)

	response, err := client.Do(request)
	if err != nil {
		return "", 0, fmt.Errorf("request failed: %w", err)
	}
	defer response.Body.Close()

	data, err := io.ReadAll(io.LimitReader(response.Body, maxResponseBody+1))
	if err != nil {
		return "", response.StatusCode, fmt.Errorf("cannot read response: %w", err)
	}
	if len(data) > maxResponseBody {
		return "", response.StatusCode, fmt.Errorf("response is larger than %d MiB", maxResponseBody>>20)
	}
	return string(data), response.StatusCode, nil
}

// splitArgs splits the raw plugin argument string with POSIX-like quoting so
// URLs and future arguments can contain spaces. Single quotes are literal;
// double quotes accept backslash escapes.
func splitArgs(raw string) ([]string, error) {
	var args []string
	var current strings.Builder
	var quote byte
	escaped := false
	started := false

	appendArg := func() {
		if started {
			args = append(args, current.String())
			current.Reset()
			started = false
		}
	}

	for i := 0; i < len(raw); i++ {
		c := raw[i]
		if escaped {
			current.WriteByte(c)
			escaped = false
			started = true
			continue
		}
		if quote != 0 {
			if quote == '"' && c == '\\' {
				escaped = true
				continue
			}
			if c == quote {
				quote = 0
				continue
			}
			current.WriteByte(c)
			started = true
			continue
		}
		switch c {
		case '\'', '"':
			quote = c
			started = true
		case '\\':
			escaped = true
			started = true
		case ' ', '\t', '\r', '\n':
			appendArg()
		default:
			current.WriteByte(c)
			started = true
		}
	}
	if escaped {
		current.WriteByte('\\')
	}
	if quote != 0 {
		return nil, errors.New("unterminated quote")
	}
	appendArg()
	return args, nil
}
