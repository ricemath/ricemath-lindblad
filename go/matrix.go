package lindblad

func get[X any](a []X, i int) X {
	if i >= 0 && i < len(a) {
		return a[i]
	}
	var zero X
	return zero
}

func set[X any](a []X, i int, v X) {
	if i >= 0 && i < len(a) {
		a[i] = v
	}
}

func hermAt[T Float](a []Complex[T], d, i, j int) Complex[T] {
	if i > j {
		return get(a, i*d+j)
	}
	if i < j {
		return get(a, j*d+i).Conj()
	}
	return ComplexReal(get(a, i*d+i).Re)
}
