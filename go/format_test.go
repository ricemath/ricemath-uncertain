package uncertain

import (
	"bufio"
	"encoding/json"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func fmtStyle(s string) Style {
	switch s {
	case "PlusMinus":
		return StylePlusMinus
	case "PlusMinusSign":
		return StylePlusMinusSign
	case "Parenthesis":
		return StyleParenthesis
	case "Latex":
		return StyleLatex
	}
	return StylePercent
}

func fmtExponent(s string) Exponent {
	switch s {
	case "Auto":
		return ExponentAuto
	case "Never":
		return ExponentNever
	case "Always":
		return ExponentAlways
	}
	return ExponentEngineering
}

func fmtDigits(n int) Digits {
	switch n {
	case 1:
		return DigitsOne
	case 2:
		return DigitsTwo
	}
	return DigitsThree
}

func TestFormatReplayFixture(t *testing.T) {
	f, err := os.Open(repoPath(t, "tests/fixtures/format.json"))
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if cerr := f.Close(); cerr != nil {
			t.Error(cerr)
		}
	}()
	sc := bufio.NewScanner(f)
	sc.Buffer(make([]byte, 1<<20), 1<<20)
	sc.Scan() // header
	n := 0
	for sc.Scan() {
		var c struct {
			V, U       float64
			Digits     int
			Style      string
			Exponent   string
			AlwaysSign bool `json:"always_sign"`
			Text       string
			Rv, Ru     string
		}
		if err := json.Unmarshal(sc.Bytes(), &c); err != nil {
			t.Fatal(err)
		}
		n++
		o := FormatOptions{Digits: fmtDigits(c.Digits), Style: fmtStyle(c.Style), Exponent: fmtExponent(c.Exponent), AlwaysSign: c.AlwaysSign}
		got, err := FormatUncertain(c.V, c.U, o)
		if err != nil || got != c.Text {
			t.Fatalf("format(%v, %v, %+v) = %q, %v; want %q", c.V, c.U, o, got, err, c.Text)
		}
		if c.Style == "Percent" {
			continue
		}
		v, u, err := ParseUncertain(c.Text, ParseOptions{})
		rv := mustFloat(t, c.Rv)
		ru := mustFloat(t, c.Ru)
		if err != nil || math.Float64bits(v) != math.Float64bits(rv) || math.Float64bits(u) != math.Float64bits(ru) {
			t.Fatalf("parse(%q) = %v, %v, %v; want %v, %v", c.Text, v, u, err, rv, ru)
		}
	}
	if n < 300 {
		t.Fatalf("only %d cases", n)
	}
}

func TestFormatDocumentedForms(t *testing.T) {
	one := func(s Style, e Exponent, sign bool) FormatOptions {
		return FormatOptions{Digits: DigitsOne, Style: s, Exponent: e, AlwaysSign: sign}
	}
	tests := []struct {
		v, u float64
		o    FormatOptions
		want string
	}{
		{0.2, 0.01, FormatOptions{}, "0.200+/-0.010"},
		{0.2, 0.01, one(StylePlusMinus, ExponentAuto, false), "0.20+/-0.01"},
		{0.2, 0.01, one(StylePlusMinus, ExponentAlways, false), "(2.0+/-0.1)e-01"},
		{0.2, 0.01, one(StyleParenthesis, ExponentAuto, true), "+0.20(1)"},
		{3.1415, 0, FormatOptions{}, "3.1415+/-0"},
		{1.234, 0.056, FormatOptions{}, "1.234+/-0.056"},
	}
	for _, c := range tests {
		got, err := FormatUncertain(c.v, c.u, c.o)
		if err != nil || got != c.want {
			t.Errorf("format(%v, %v) = %q, %v; want %q", c.v, c.u, got, err, c.want)
		}
	}
	if got, ferr := FormatUncertainF32(0.5, 0.25, FormatOptions{}); ferr != nil || got != "0.50+/-0.25" {
		t.Errorf("f32: %q", got)
	}
	x, nerr := New(1.234, 0.056)
	if nerr != nil {
		t.Fatal(nerr)
	}
	if x.String() != "1.234+/-0.056" {
		t.Errorf("String: %q", x.String())
	}
}

func TestFormatNegativeUncertainty(t *testing.T) {
	if _, err := FormatUncertain(1, -0.5, FormatOptions{}); !errors.Is(err, ErrFormatNegativeUncertainty) {
		t.Errorf("want negative uncertainty error, got %v", err)
	}
}

func TestParseTexts(t *testing.T) {
	for _, c := range parseOKTable {
		gv, gu, err := ParseUncertain(c.text, ParseOptions{})
		if err != nil {
			t.Errorf("parse(%q): %v", c.text, err)
			continue
		}
		ev := mustFloat(t, c.v)
		eu := mustFloat(t, c.u)
		if math.Float64bits(gv) != math.Float64bits(ev) {
			t.Errorf("value of %q: %v want %v", c.text, gv, ev)
		}
		if strings.Contains(c.text, "%") {
			if math.Abs(gu-eu) > eu*1e-3 {
				t.Errorf("percent of %q: %v", c.text, gu)
			}
		} else if math.Float64bits(gu) != math.Float64bits(eu) {
			t.Errorf("uncertainty of %q: %v want %v", c.text, gu, eu)
		}
	}
}

func TestParseSpecialAndImplied(t *testing.T) {
	if v, u, err := ParseUncertain("nan+/-0.50", ParseOptions{}); err != nil || !math.IsNaN(v) || u != 0.5 {
		t.Errorf("nan: %v %v %v", v, u, err)
	}
	if v, u, perr := ParseUncertain("-inf +/- 1", ParseOptions{}); perr != nil || !math.IsInf(v, -1) || u != 1 {
		t.Errorf("-inf: %v %v", v, u)
	}
	if _, u, perr := ParseUncertain("0.5+/-inf", ParseOptions{}); perr != nil || !math.IsInf(u, 1) {
		t.Errorf("inf: %v", u)
	}
	o := ParseOptions{ImpliedLastDigit: true}
	for text, want := range map[string][2]float64{"1.234": {1.234, 0.001}, "1.5e3": {1500, 100}, "12": {12, 1}, "1.234+/-0.1": {1.234, 0.1}} {
		if v, u, err := ParseUncertain(text, o); err != nil || v != want[0] || u != want[1] {
			t.Errorf("implied %q: %v %v %v", text, v, u, err)
		}
	}
	y, err := ParseUncertainValue("1.234(56)")
	if err != nil || y.Nominal() != 1.234 || y.StdDev() != 0.056 {
		t.Errorf("ParseUncertainValue: %v %v", y, err)
	}
	if _, err := ParseUncertainValue("1.0+/-nan"); err == nil {
		t.Error("NaN uncertainty must fail")
	}
}

func TestParseInvalidTexts(t *testing.T) {
	for _, c := range parseBadTable {
		_, _, err := ParseUncertain(c.text, ParseOptions{})
		var pe *ParseError
		if !errors.As(err, &pe) || pe.Kind != c.kind || pe.Pos != c.pos {
			t.Errorf("parse(%q): %v; want kind %d at %d", c.text, err, c.kind, c.pos)
		}
	}
	_, _, err := ParseUncertain(strings.Repeat("1", 1500), ParseOptions{})
	var pe *ParseError
	if !errors.As(err, &pe) || pe.Kind != ParseTooLong {
		t.Errorf("long text: %v", err)
	}
}

func mustFloat(t *testing.T, text string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(text, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}
