package main

import (
	"errors"
	"fmt"

	uncertain "ricemath.com/uncertain"
)

func main() {
	_, err := uncertain.New(1, -0.1)
	fmt.Println("error:", err)
	fmt.Println("invalid deviation:", errors.Is(err, uncertain.ErrInvalidStdDev))
	var length *uncertain.LengthMismatchError
	err = uncertain.AddBatch(make([]uncertain.Fixed[float64], 2), make([]uncertain.Fixed[float64], 1), make([]uncertain.Fixed[float64], 2))
	fmt.Println("length mismatch:", errors.As(err, &length), length.A, length.B, length.Out)
}