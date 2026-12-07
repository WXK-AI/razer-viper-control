package ipc

import (
	"bufio"
	"context"
	"encoding/json"
	"errors"
	"net"
	"os"
)

type Request struct {
	ID     int64           `json:"id"`
	Method string          `json:"method"`
	Params json.RawMessage `json:"params,omitempty"`
}

type Response struct {
	ID     int64           `json:"id"`
	Result json.RawMessage `json:"result,omitempty"`
	Error  string          `json:"error,omitempty"`
}

type Handler func(method string, params json.RawMessage) (any, error)

type Server struct {
	socketPath string
	listener   net.Listener
	handler    Handler
}

func Listen(socketPath string, handler Handler) (*Server, error) {
	_ = os.Remove(socketPath)
	ln, err := net.Listen("unix", socketPath)
	if err != nil {
		return nil, err
	}
	if err := os.Chmod(socketPath, 0o600); err != nil {
		ln.Close()
		return nil, err
	}
	return &Server{socketPath: socketPath, listener: ln, handler: handler}, nil
}

func (s *Server) Addr() string { return s.socketPath }

func (s *Server) Serve(ctx context.Context) error {
	go func() {
		<-ctx.Done()
		_ = s.listener.Close()
	}()
	for {
		conn, err := s.listener.Accept()
		if err != nil {
			if errors.Is(err, net.ErrClosed) || ctx.Err() != nil {
				return nil
			}
			continue
		}
		go s.handleConn(conn)
	}
}

func (s *Server) handleConn(c net.Conn) {
	defer c.Close()
	sc := bufio.NewScanner(c)
	sc.Buffer(make([]byte, 0, 16*1024), 1024*1024)
	enc := json.NewEncoder(c)
	for sc.Scan() {
		var req Request
		if err := json.Unmarshal(sc.Bytes(), &req); err != nil {
			_ = enc.Encode(Response{ID: 0, Error: err.Error()})
			continue
		}
		res, err := s.handler(req.Method, req.Params)
		if err != nil {
			_ = enc.Encode(Response{ID: req.ID, Error: err.Error()})
			continue
		}
		raw, err := json.Marshal(res)
		if err != nil {
			_ = enc.Encode(Response{ID: req.ID, Error: err.Error()})
			continue
		}
		_ = enc.Encode(Response{ID: req.ID, Result: raw})
	}
}

func (s *Server) Close() error {
	err := s.listener.Close()
	_ = os.Remove(s.socketPath)
	return err
}

func Call(socketPath, method string, params any, out any) error {
	c, err := net.Dial("unix", socketPath)
	if err != nil {
		return err
	}
	defer c.Close()

	var rawParams json.RawMessage
	if params != nil {
		rawParams, err = json.Marshal(params)
		if err != nil {
			return err
		}
	}
	if err := json.NewEncoder(c).Encode(Request{ID: 1, Method: method, Params: rawParams}); err != nil {
		return err
	}
	var resp Response
	if err := json.NewDecoder(c).Decode(&resp); err != nil {
		return err
	}
	if resp.Error != "" {
		return errors.New(resp.Error)
	}
	if out != nil && len(resp.Result) > 0 {
		return json.Unmarshal(resp.Result, out)
	}
	return nil
}
