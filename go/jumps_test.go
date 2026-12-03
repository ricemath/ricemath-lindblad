package lindblad

import "testing"

func TestNormalizeKetJumpProbabilitiesApplyJumpReplayF64(t *testing.T) { dynamicsReplay[float64](t) }

func TestNormalizeKetTinyAndHugeF32(t *testing.T) {
	for _, e := range []int{-100, 100} {
		scale := scalePow2(float32(1), e)
		psi := []Complex[float32]{{scale, -scale}, {scale, 0}}
		out := zeros[float32](2)
		norm, err := NormalizeKet(2, psi, out)
		require(t, err == nil && isFinite(norm) && norm > 0)
		require(t, near(out[0].NormSqr()+out[1].NormSqr(), float32(1), 8))
		for i, z := range out {
			require(t, z.IsFinite() && near(float32(z.Re*(norm/scale)), psi[i].Re/scale, 8))
		}
	}
}
