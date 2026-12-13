// Package fixture reads the shared, independently generated oracle data.
package fixture

import (
	"bytes"
	"encoding/json"
	"fmt"
	"os"
	"strconv"
)

// Case describes an oracle input and its expression.
type Case struct {
	ID                  int         `json:"id"`
	Function            string      `json:"function"`
	Nominals            []float64   `json:"nominals"`
	Covariance          [][]float64 `json:"covariance"`
	Expression          Node        `json:"expression"`
	Composed            bool        `json:"composed"`
	UndefinedDerivative bool        `json:"undefined_derivative"`
}

// Node is an expression, input reference, or constant.
type Node struct {
	Op       string   `json:"op"`
	Args     []Node   `json:"args"`
	Input    *int     `json:"input"`
	Constant *float64 `json:"constant"`
}

// ReadCases reads the cases array in a generator document.
func ReadCases(path string) ([]Case, error) {
	data, err := os.ReadFile(path) //nolint:gosec // Callers choose repository fixture paths.
	if err != nil {
		return nil, fmt.Errorf("read cases: %w", err)
	}
	var document struct {
		Cases []Case `json:"cases"`
	}
	if err = json.Unmarshal(data, &document); err != nil {
		return nil, fmt.Errorf("decode cases: %w", err)
	}
	return document.Cases, nil
}

// ReadJSONL reads the mandatory header followed by the oracle rows.
func ReadJSONL(path string) (header map[string]any, rows []map[string]any, err error) {
	data, err := os.ReadFile(path) //nolint:gosec // Callers choose repository fixture paths.
	if err != nil {
		return nil, nil, fmt.Errorf("read JSONL: %w", err)
	}
	lines := bytes.Split(bytes.TrimSpace(data), []byte("\n"))
	var header map[string]any
	if err = json.Unmarshal(lines[0], &header); err != nil {
		return nil, nil, fmt.Errorf("decode header: %w", err)
	}
	rows := make([]map[string]any, 0, len(lines)-1)
	for _, line := range lines[1:] {
		var row map[string]any
		if err = json.Unmarshal(line, &row); err != nil {
			return nil, nil, fmt.Errorf("decode row: %w", err)
		}
		rows = append(rows, row)
	}
	return header, rows, nil
}

// Number converts a decoded JSON number or numeric string, including nan and inf.
func Number(v any) (float64, error) {
	switch value := v.(type) {
	case float64:
		return value, nil
	case json.Number:
		return Number(string(value))
	case string:
		number, err := strconv.ParseFloat(value, 64)
		if err != nil {
			return 0, fmt.Errorf("decode number: %w", err)
		}
		return number, nil
	default:
		return 0, fmt.Errorf("unsupported JSON number %T", v)
	}
}

// Tolerance returns the function override or the default relative tolerance.
func Tolerance(header map[string]any, function string) float64 {
	if overrides, ok := header["tolerance_rel_by_function"].(map[string]any); ok {
		if value, exists := overrides[function]; exists {
			return toleranceNumber(value)
		}
	}
	return toleranceNumber(header["tolerance_rel"])
}

func toleranceNumber(value any) float64 {
	number, err := Number(value)
	if err != nil {
		return 0
	}
	return number
}
