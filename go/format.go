package uncertain

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
)

// Digits is the number of significant digits of the uncertainty.
type Digits uint8

// Digits values. The zero value is two digits.
const (
	DigitsTwo Digits = iota
	DigitsOne
	DigitsThree
)

func (d Digits) count() int {
	switch d {
	case DigitsTwo:
		return 2
	case DigitsOne:
		return 1
	case DigitsThree:
		return 3
	}
	return 2
}

// Style is the text form of a value with uncertainty. The zero value is StylePlusMinus.
type Style uint8

// Style values.
const (
	StylePlusMinus Style = iota
	StylePlusMinusSign
	StyleParenthesis
	StyleLatex
	StylePercent
)

// Exponent selects when a power of ten is written. The zero value is ExponentAuto.
type Exponent uint8

// Exponent values.
const (
	ExponentAuto Exponent = iota
	ExponentNever
	ExponentAlways
	ExponentEngineering
)

// FormatOptions are the options of FormatUncertain. The zero value is the default form.
type FormatOptions struct {
	Digits     Digits
	Style      Style
	Exponent   Exponent
	AlwaysSign bool
}

// ParseOptions are the options of ParseUncertain.
type ParseOptions struct {
	// ImpliedLastDigit reads a plain number as uncertain by 1 at its last written digit.
	ImpliedLastDigit bool
}

// FormatError describes a value that cannot be written.
type FormatError uint8

// FormatError values match the Rust variants.
const (
	ErrFormatNegativeUncertainty FormatError = iota + 1
	ErrFormatTooWide
)

func (e FormatError) Error() string {
	switch e {
	case ErrFormatNegativeUncertainty:
		return "the uncertainty is negative"
	case ErrFormatTooWide:
		return "the number has too many digits"
	default:
		return "unknown format error"
	}
}

// ParseErrorKind names the reason a text does not read.
type ParseErrorKind uint8

// ParseErrorKind values match the Rust variants in declaration order.
const (
	ParseEmpty ParseErrorKind = iota + 1
	ParseNoDigits
	ParseTwoDecimalPoints
	ParseBadExponent
	ParseMissingCloseParen
	ParseNegativeUncertainty
	ParseUnexpectedChar
	ParseTrailingText
	ParseTooLong
	ParseInvalidUncertainty
)

// ParseError is the error of ParseUncertain. Pos is a byte position.
type ParseError struct {
	Kind ParseErrorKind
	Pos  int
}

func (e *ParseError) Error() string {
	what := [...]string{
		"", "empty text", "a number has no digit", "two decimal points", "an exponent has no digit",
		"missing closing parenthesis", "negative uncertainty", "unexpected character", "text after the end",
		"number too long", "not a valid uncertain value",
	}
	return fmt.Sprintf("%s at byte %d", what[e.Kind], e.Pos)
}

const (
	fmtCap   = 800
	fmtBuf   = 1400
	autoLow  = -5
	autoHigh = 15
)

// dec is a non-negative integer D times 10^e; d holds the digits of D, least significant first.
type dec struct {
	d []byte
	e int
}

func decZero() dec { return dec{d: []byte{0}} }

func (x dec) isZero() bool { return len(x.d) == 1 && x.d[0] == 0 }

func (x dec) topExp() int {
	if x.isZero() {
		return math.MinInt32
	}
	return len(x.d) - 1 + x.e
}

func (x dec) get(i int) byte {
	if i < len(x.d) {
		return x.d[i]
	}
	return 0
}

func (x *dec) trim() {
	for len(x.d) > 1 && x.d[len(x.d)-1] == 0 {
		x.d = x.d[:len(x.d)-1]
	}
}

// decFromFloat returns the exact value of a finite, non-negative float.
func decFromFloat(v float64) (dec, bool) {
	if v == 0 {
		return decZero(), true
	}
	s := strconv.FormatFloat(v, 'e', 800, 64) // exact: a double has at most 767 significant digits
	mant, expo, _ := strings.Cut(s, "e")
	e10, err := strconv.Atoi(expo)
	if err != nil {
		return dec{}, false
	}
	digits := strings.Replace(mant, ".", "", 1)
	e := e10 - (len(digits) - 1)
	out := dec{d: make([]byte, len(digits)), e: e}
	for i := range digits {
		out.d[len(digits)-1-i] = digits[i] - '0'
	}
	// Remove trailing zeros (least significant) into the exponent, then leading zeros.
	k := 0
	for k < len(out.d)-1 && out.d[k] == 0 {
		k++
	}
	out.d = out.d[k:]
	out.e += k
	out.trim()
	if len(out.d) > fmtCap {
		return dec{}, false
	}
	return out, true
}

func (x *dec) increment() bool {
	for i := 0; ; i++ {
		if i == len(x.d) {
			if len(x.d) == fmtCap {
				return false
			}
			x.d = append(x.d, 1)
			return true
		}
		if x.d[i] == 9 {
			x.d[i] = 0
		} else {
			x.d[i]++
			return true
		}
	}
}

// roundTo rounds to a multiple of 10^p (half to even).
func (x dec) roundTo(p int) (dec, bool) {
	out := decZero()
	out.e = p
	if x.isZero() {
		return out, true
	}
	if p <= x.e {
		shift := x.e - p
		if shift+len(x.d) > fmtCap {
			return dec{}, false
		}
		out.d = make([]byte, shift+len(x.d))
		copy(out.d[shift:], x.d)
		return out, true
	}
	k := p - x.e
	first := x.get(k - 1)
	rest := false
	for i := 0; i < k-1 && i < len(x.d); i++ {
		if x.d[i] != 0 {
			rest = true
		}
	}
	kept := x.get(k)
	if k < len(x.d) {
		out.d = append([]byte(nil), x.d[k:]...)
	}
	if first > 5 || (first == 5 && (rest || kept%2 == 1)) {
		if !out.increment() {
			return dec{}, false
		}
	}
	out.trim()
	return out, true
}

// roundSig rounds to n significant digits; a carry keeps n digits.
func (x dec) roundSig(n int) (dec, bool) {
	p := x.topExp() - (n - 1)
	r, ok := x.roundTo(p)
	if !ok {
		return dec{}, false
	}
	if len(r.d) > n {
		r = dec{d: make([]byte, n), e: p + 1}
		r.d[n-1] = 1
	}
	return r, true
}

func writeFixed(w *strings.Builder, r dec, place int) {
	digit := func(i int) byte { return '0' + r.d[len(r.d)-1-i] }
	n := len(r.d)
	if place >= 0 {
		for i := 0; i < n; i++ {
			w.WriteByte(digit(i))
		}
		if !r.isZero() {
			w.WriteString(strings.Repeat("0", place))
		}
		return
	}
	f := -place
	if n > f {
		for i := 0; i < n-f; i++ {
			w.WriteByte(digit(i))
		}
		w.WriteByte('.')
		for i := n - f; i < n; i++ {
			w.WriteByte(digit(i))
		}
		return
	}
	w.WriteString("0.")
	w.WriteString(strings.Repeat("0", f-n))
	for i := 0; i < n; i++ {
		w.WriteByte(digit(i))
	}
}

func separator(s Style) string {
	switch s {
	case StylePlusMinusSign, StylePercent:
		return " ± "
	case StyleLatex:
		return " \\pm "
	case StylePlusMinus, StyleParenthesis:
		return "+/-"
	}
	return "+/-"
}

func writeSpecial(w *strings.Builder, x float64, alwaysSign bool) {
	switch {
	case math.IsNaN(x):
		w.WriteString("nan")
	case math.Signbit(x):
		w.WriteString("-inf")
	case alwaysSign:
		w.WriteString("+inf")
	default:
		w.WriteString("inf")
	}
}

// shortestText mirrors Rust `{}` (sci false) and `{:e}` (sci true).
func shortestText(v float64, bits int, sci bool) string {
	if !sci {
		return strconv.FormatFloat(v, 'f', -1, bits)
	}
	s := strconv.FormatFloat(v, 'e', -1, bits)
	mant, expo, _ := strings.Cut(s, "e")
	e, err := strconv.Atoi(expo)
	if err != nil {
		return s
	}
	return mant + "e" + strconv.Itoa(e)
}

func writeShortest(w *strings.Builder, v float64, bits int, sci, alwaysSign bool) {
	if math.IsNaN(v) || math.IsInf(v, 0) {
		writeSpecial(w, v, alwaysSign)
		return
	}
	if alwaysSign && !math.Signbit(v) {
		w.WriteByte('+')
	}
	w.WriteString(shortestText(v, bits, sci))
}

func writeExpSuffix(w *strings.Builder, s Style, e int) {
	if s == StyleLatex {
		fmt.Fprintf(w, " \\times 10^{%d}", e)
		return
	}
	sign := '+'
	if e < 0 {
		sign = '-'
		e = -e
	}
	fmt.Fprintf(w, "e%c%02d", sign, e)
}

// formatNonFinite writes the result when the value or the uncertainty is not finite.
func formatNonFinite(w *strings.Builder, value, u float64, o FormatOptions, bits int, sep string) error {
	writeShortest(w, value, bits, false, o.AlwaysSign)
	w.WriteString(sep)
	switch {
	case math.IsNaN(u) || math.IsInf(u, 0):
		writeSpecial(w, u, false)
	case u == 0:
		w.WriteByte('0')
	default:
		ud, ok := decFromFloat(u)
		if !ok {
			return ErrFormatTooWide
		}
		r, ok := ud.roundSig(o.Digits.count())
		if !ok {
			return ErrFormatTooWide
		}
		writeFixed(w, r, r.e)
	}
	return nil
}

// formatZeroUncertainty writes a finite value with uncertainty 0.
func formatZeroUncertainty(w *strings.Builder, value float64, vdec dec, o FormatOptions, bits int) {
	top := vdec.topExp()
	inRange := top >= autoLow && top <= autoHigh
	sci := false
	switch o.Exponent {
	case ExponentAlways:
		sci = !vdec.isZero()
	case ExponentAuto, ExponentEngineering:
		sci = !vdec.isZero() && !inRange
	case ExponentNever:
	}
	writeShortest(w, value, bits, sci, o.AlwaysSign)
	w.WriteString([...]string{"+/-0", " ± 0", "(0)", " \\pm 0", " ± 0 %"}[o.Style])
}

// formatExponent chooses the exponent of the common scale for the top exponent m.
func formatExponent(e Exponent, m int) (hasExp bool, exp int) {
	switch e {
	case ExponentAlways:
		return true, m
	case ExponentAuto:
		if m < autoLow || m > autoHigh {
			return true, m
		}
	case ExponentEngineering:
		return true, floorDiv(m, 3) * 3
	case ExponentNever:
	}
	return false, 0
}

// formatPercentTail writes the relative uncertainty in percent.
func formatPercentTail(w *strings.Builder, value, u float64) error {
	rel := u / math.Abs(value) * 100
	if !math.IsInf(rel, 0) && !math.IsNaN(rel) {
		rd, ok := decFromFloat(rel)
		if !ok {
			return ErrFormatTooWide
		}
		rr, ok := rd.roundSig(2)
		if !ok {
			return ErrFormatTooWide
		}
		writeFixed(w, rr, rr.e)
	} else {
		w.WriteString("inf")
	}
	w.WriteString(" %")
	return nil
}

// formatParenthesisTail writes the uncertainty digits in parentheses.
func formatParenthesisTail(w *strings.Builder, r dec, place int) {
	w.WriteByte('(')
	if place < 0 && len(r.d) <= -place {
		for i := len(r.d) - 1; i >= 0; i-- {
			w.WriteByte('0' + r.d[i])
		}
	} else {
		writeFixed(w, r, place)
	}
	w.WriteByte(')')
}

func formatImpl(value, u float64, o FormatOptions, bits int) (string, error) {
	if u < 0 {
		return "", ErrFormatNegativeUncertainty
	}
	var w strings.Builder
	sep := separator(o.Style)
	finite := !math.IsNaN(value) && !math.IsInf(value, 0)
	var vdec dec
	if finite {
		var ok bool
		if vdec, ok = decFromFloat(math.Abs(value)); !ok {
			return "", ErrFormatTooWide
		}
	}
	uFinite := !math.IsNaN(u) && !math.IsInf(u, 0)
	if !finite || !uFinite {
		if err := formatNonFinite(&w, value, u, o, bits, sep); err != nil {
			return "", err
		}
		return w.String(), nil
	}
	if u == 0 {
		formatZeroUncertainty(&w, value, vdec, o, bits)
		return w.String(), nil
	}
	if err := formatRounded(&w, value, u, vdec, o, sep); err != nil {
		return "", err
	}
	return w.String(), nil
}

// formatRounded writes a finite value with a finite uncertainty above 0.
func formatRounded(w *strings.Builder, value, u float64, vdec dec, o FormatOptions, sep string) error {
	ud, ok := decFromFloat(u)
	if !ok {
		return ErrFormatTooWide
	}
	r, ok := ud.roundSig(o.Digits.count())
	if !ok {
		return ErrFormatTooWide
	}
	v, ok := vdec.roundTo(r.e)
	if !ok {
		return ErrFormatTooWide
	}
	m := max(v.topExp(), r.topExp())
	hasExp, exp := formatExponent(o.Exponent, m)
	place := r.e - exp
	group := hasExp && (o.Style == StylePlusMinus || o.Style == StylePlusMinusSign || o.Style == StyleLatex)
	if group {
		w.WriteByte('(')
	}
	if math.Signbit(value) {
		w.WriteByte('-')
	} else if o.AlwaysSign {
		w.WriteByte('+')
	}
	writeFixed(&w, v, place)
	switch o.Style {
	case StyleParenthesis:
		formatParenthesisTail(&w, r, place)
		if hasExp {
			writeExpSuffix(&w, o.Style, exp)
		}
	case StylePercent:
		if hasExp {
			writeExpSuffix(&w, o.Style, exp)
		}
		w.WriteString(sep)
		if err := formatPercentTail(&w, value, u); err != nil {
			return "", err
		}
	case StylePlusMinus, StylePlusMinusSign, StyleLatex:
		w.WriteString(sep)
		writeFixed(&w, r, place)
		if group {
			w.WriteByte(')')
		}
		if hasExp {
			writeExpSuffix(&w, o.Style, exp)
		}
	}
	return w.String(), nil
}

func floorDiv(a, b int) int {
	q := a / b
	if a%b != 0 && (a < 0) != (b < 0) {
		q--
	}
	return q
}

// FormatUncertain writes a value with its uncertainty as text, for example "1.234+/-0.056".
func FormatUncertain(value, uncertainty float64, o FormatOptions) (string, error) {
	return formatImpl(value, uncertainty, o, 64)
}

// FormatUncertainF32 is FormatUncertain for single-precision inputs.
func FormatUncertainF32(value, uncertainty float32, o FormatOptions) (string, error) {
	return formatImpl(float64(value), float64(uncertainty), o, 32)
}

// String writes the value with the default options.
func (u Uncertain) String() string {
	s, err := FormatUncertain(u.Nominal(), u.StdDev(), FormatOptions{})
	if err != nil {
		return err.Error()
	}
	return s
}

// ParseUncertainValue reads text with ParseUncertain and makes an Uncertain.
func ParseUncertainValue(text string) (Uncertain, error) {
	v, u, err := ParseUncertain(text, ParseOptions{})
	if err != nil {
		return Uncertain{}, err
	}
	r, err2 := New(v, u)
	if err2 != nil {
		return Uncertain{}, &ParseError{Kind: ParseInvalidUncertainty}
	}
	return r, nil
}

type mant struct {
	signPos int
	neg     bool
	a, b    int
	frac    int64
	special *float64
}

type textParser struct {
	s string
	i int
}

func perr(kind ParseErrorKind, pos int) error { return &ParseError{Kind: kind, Pos: pos} }

func (p *textParser) peek() int {
	if p.i < len(p.s) {
		return int(p.s[p.i])
	}
	return -1
}

func (p *textParser) ws() {
	for p.i < len(p.s) && strings.IndexByte(" \t\n\r", p.s[p.i]) >= 0 {
		p.i++
	}
}

func (p *textParser) eat(lit string) bool {
	if strings.HasPrefix(p.s[p.i:], lit) {
		p.i += len(lit)
		return true
	}
	return false
}

func (p *textParser) eatNoCase(lit string) bool {
	n := len(lit)
	if len(p.s) >= p.i+n && strings.EqualFold(p.s[p.i:p.i+n], lit) {
		p.i += n
		return true
	}
	return false
}

func isDigit(c int) bool { return c >= '0' && c <= '9' }

func isAlpha(c int) bool { return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') }

func (p *textParser) mantissa() (mant, error) {
	m := mant{signPos: p.i}
	if p.eat("-") || p.eat("−") {
		m.neg = true
	} else {
		p.eat("+")
	}
	m.a, m.b = p.i, p.i
	if isAlpha(p.peek()) {
		var x float64
		switch {
		case p.eatNoCase("nan"):
			x = math.NaN()
		case p.eatNoCase("infinity") || p.eatNoCase("inf"):
			x = math.Inf(1)
			if m.neg {
				x = math.Inf(-1)
			}
		default:
			return m, perr(ParseUnexpectedChar, p.i)
		}
		m.special = &x
		m.b = p.i
		return m, nil
	}
	digits, point := 0, false
scan:
	for {
		c := p.peek()
		switch {
		case c == '.':
			if point {
				return m, perr(ParseTwoDecimalPoints, p.i)
			}
			point = true
		case isDigit(c):
			digits++
			if point {
				m.frac++
			}
		default:
			break scan
		}
		p.i++
	}
	if digits == 0 {
		return m, perr(ParseNoDigits, p.i)
	}
	m.b = p.i
	return m, nil
}

func (p *textParser) expPart() (exp int64, own bool, err error) {
	if c := p.peek(); c != 'e' && c != 'E' {
		return 0, false, nil
	}
	at := p.i
	p.i++
	n, err := p.intPart(at)
	return n, true, err
}

func (p *textParser) intPart(at int) (int64, error) {
	neg := false
	if p.eat("-") || p.eat("−") {
		neg = true
	} else {
		p.eat("+")
	}
	var n int64
	seen := false
	for isDigit(p.peek()) {
		n = min(n*10+int64(p.s[p.i]-'0'), 1_000_000)
		seen = true
		p.i++
	}
	if !seen {
		return 0, perr(ParseBadExponent, at)
	}
	if neg {
		return -n, nil
	}
	return n, nil
}

func (p *textParser) expSuffix() (int64, error) {
	save := p.i
	p.ws()
	if e, ok, err := p.expPart(); err != nil || ok {
		return e, err
	}
	if p.eat("×") || p.eat("\\times") || p.eat("x") || p.eat("*") {
		p.ws()
		if p.eat("10") {
			p.ws()
			if p.eat("^") {
				p.ws()
				braced := p.eat("{")
				p.ws()
				e, err := p.intPart(p.i)
				if err != nil {
					return 0, err
				}
				p.ws()
				if braced && !p.eat("}") {
					return 0, perr(ParseUnexpectedChar, p.i)
				}
				return e, nil
			}
		}
		return 0, perr(ParseUnexpectedChar, p.i)
	}
	p.i = save
	return 0, nil
}

func (p *textParser) sep() bool {
	return p.eat("+/-") || p.eat("+-") || p.eat("\\pm") || p.eat("±")
}

func (p *textParser) number(m mant, exp int64, pos int) (float64, error) {
	if m.special != nil {
		return *m.special, nil
	}
	sign := ""
	if m.neg {
		sign = "-"
	}
	text := sign + p.s[m.a:m.b] + "e" + strconv.FormatInt(exp, 10)
	if len(text) > fmtBuf {
		return 0, perr(ParseTooLong, pos)
	}
	f, err := strconv.ParseFloat(text, 64)
	if err != nil && !errors.Is(err, strconv.ErrRange) {
		return 0, perr(ParseUnexpectedChar, pos)
	}
	return f, nil
}

func (p *textParser) unsignedUnc() (mant, int64, error) {
	m, err := p.mantissa()
	if err != nil {
		return m, 0, err
	}
	if m.neg {
		return m, 0, perr(ParseNegativeUncertainty, m.signPos)
	}
	e, _, err := p.expPart()
	return m, e, err
}

func (p *textParser) finish() error {
	p.ws()
	if p.i < len(p.s) {
		return perr(ParseTrailingText, p.i)
	}
	return nil
}

func (p *textParser) grouped() (value, unc float64, err error) {
	p.i++
	p.ws()
	vm, err := p.mantissa()
	if err != nil {
		return 0, 0, err
	}
	ve, _, err := p.expPart()
	if err != nil {
		return 0, 0, err
	}
	p.ws()
	at := p.i
	if !p.sep() {
		return 0, 0, perr(ParseUnexpectedChar, at)
	}
	p.ws()
	um, ue, err := p.unsignedUnc()
	if err != nil {
		return 0, 0, err
	}
	p.ws()
	if !p.eat(")") {
		return 0, 0, perr(ParseMissingCloseParen, p.i)
	}
	e, err := p.expSuffix()
	if err != nil {
		return 0, 0, err
	}
	err = p.finish()
	if err != nil {
		return 0, 0, err
	}
	v, err := p.number(vm, ve+e, vm.a)
	if err != nil {
		return 0, 0, err
	}
	u, err := p.number(um, ue+e, um.a)
	return v, u, err
}

// concise reads the form "1.234(56)"; p.i is after the open parenthesis.
func (p *textParser) concise(vm mant) (value, unc float64, err error) {
	p.ws()
	var um mant
	um, err = p.mantissa()
	if err != nil {
		return 0, 0, err
	}
	if um.neg {
		return 0, 0, perr(ParseNegativeUncertainty, um.signPos)
	}
	p.ws()
	if !p.eat(")") {
		return 0, 0, perr(ParseMissingCloseParen, p.i)
	}
	var e int64
	e, err = p.expSuffix()
	if err != nil {
		return 0, 0, err
	}
	err = p.finish()
	if err != nil {
		return 0, 0, err
	}
	shift := -vm.frac
	if strings.Contains(p.s[um.a:um.b], ".") {
		shift = 0
	}
	var v float64
	v, err = p.number(vm, e, vm.a)
	if err != nil {
		return 0, 0, err
	}
	var u float64
	u, err = p.number(um, e+shift, um.a)
	return v, u, err
}

// withSeparator reads the uncertainty after a separator, with an optional percent sign.
func (p *textParser) withSeparator(value float64) (unc float64, err error) {
	p.ws()
	um, ue, err := p.unsignedUnc()
	if err != nil {
		return 0, err
	}
	u, err := p.number(um, ue, um.a)
	if err != nil {
		return 0, err
	}
	save := p.i
	p.ws()
	if p.eat("%") {
		u = math.Abs(value) * u / 100
	} else {
		p.i = save
	}
	err = p.finish()
	if err != nil {
		return 0, err
	}
	return u, nil
}

func (p *textParser) plain(o ParseOptions) (value, unc float64, err error) {
	vm, err := p.mantissa()
	if err != nil {
		return 0, 0, err
	}
	ve, hasOwn, err := p.expPart()
	if err != nil {
		return 0, 0, err
	}
	p.ws()
	if !hasOwn && vm.special == nil && p.peek() == '(' {
		p.i++
		return p.concise(vm)
	}
	value, err = p.number(vm, ve, vm.a)
	if err != nil {
		return 0, 0, err
	}
	at := p.i
	if p.sep() {
		u, err := p.withSeparator(value)
		if err != nil {
			return 0, 0, err
		}
		return value, u, nil
	}
	if p.i < len(p.s) {
		return 0, 0, perr(ParseTrailingText, max(at, p.i))
	}
	u := 0.0
	if o.ImpliedLastDigit && vm.special == nil {
		if f, ferr := strconv.ParseFloat("1e"+strconv.FormatInt(ve-vm.frac, 10), 64); ferr == nil {
			u = f
		}
	}
	return value, u, nil
}

// ParseUncertain reads a value and its uncertainty from text such as "1.234+/-0.056" or "1.234(56)".
// The error is a *ParseError with a byte position.
func ParseUncertain(text string, o ParseOptions) (value, uncertainty float64, err error) {
	p := &textParser{s: text}
	p.ws()
	if p.i >= len(p.s) {
		return 0, 0, perr(ParseEmpty, 0)
	}
	if p.peek() == '(' {
		return p.grouped()
	}
	return p.plain(o)
}
