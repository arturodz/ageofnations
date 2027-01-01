/* pl_mpeg by Dominic Szablewski (MIT), and the two calls the game makes without knowing its structures. */
#include <stdio.h>
#include <string.h>
#define PL_MPEG_IMPLEMENTATION
#include "pl_mpeg.h"

/* Decodes one picture and returns its time, or -1 at the end. Writes it to `rgba` if that is not null. */
double film_picture(plm_t *film, uint8_t *rgba) {
	plm_frame_t *f = plm_decode_video(film);
	if (!f) return -1;
	if (rgba) plm_frame_to_rgba(f, rgba, plm_get_width(film) * 4);
	return f->time;
}

/* Decodes the next 1152 stereo samples. */
int film_sound(plm_t *film, float *out) {
	plm_samples_t *s = plm_decode_audio(film);
	if (s) memcpy(out, s->interleaved, sizeof s->interleaved);
	return s != NULL;
}
