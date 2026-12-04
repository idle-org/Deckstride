import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { countdownBelow, documentLabel, formatClock, normalize, timeParts, values } from '../src/model.js'

const example = JSON.parse(
	readFileSync(new URL('../../docs/interfaces/examples/remote-status-v1.json', import.meta.url), 'utf8'),
)

test('normalizes the documented Deckstride status example', () => {
	const state = normalize(example)
	assert.equal(state.currentSlide, 4)
	assert.equal(state.totalSlides, 12)
	assert.equal(state.timerMode, 'countdown')
	const v = values(state)
	assert.equal(v.slide_counter, '4/12')
	assert.equal(v.next_slide, 5)
	assert.equal(v.next_slide_label, 'Slide 5')
	assert.equal(v.document_label, 'Quarterly review')
	assert.equal(v.output_label, 'LIVE')
	assert.equal(v.timer, '12:34')
	assert.equal(v.timer_title, 'Countdown')
	assert.equal(v.timer_state_label, '▶ Running')
	assert.equal(v.slide_progress, 33.3)
	assert.deepEqual([v.timer_hh, v.timer_mm, v.timer_ss], ['00', '12', '34'])
})

test('rejects other api versions and invalid slide numbers', () => {
	assert.throws(() => normalize({ ...example, api: 2 }), /api 2/)
	assert.throws(() => normalize({ ...example, currentSlide: -1 }), /currentSlide/)
	assert.throws(() => normalize({ ...example, currentSlide: 13 }), /currentSlide/)
	assert.throws(() => normalize(null), /Invalid/)
})

test('buttons stay explicit offline, without a document and while blank', () => {
	const offline = values(null)
	assert.equal(offline.document_label, 'Offline')
	assert.equal(offline.slide_counter, '--/--')
	assert.equal(offline.output_label, 'Offline')
	assert.equal(offline.timer, '--:--')
	assert.equal(offline.timer_hh, '--')

	const empty = values(
		normalize({ api: 1, ready: true, documentLoaded: false, currentSlide: 0, totalSlides: 0, blanked: false }),
	)
	assert.equal(empty.document_label, 'No document')
	assert.equal(empty.slide_counter, '--/--')
	assert.equal(empty.output_label, 'No document')
	assert.equal(empty.next_slide, null)

	const last = values(normalize({ ...example, currentSlide: 12, blanked: true, displayedSlide: null }))
	assert.equal(last.next_slide_label, 'End')
	assert.equal(last.output_label, 'BLANK')
	assert.equal(values(normalize({ ...example, outputs: 0 })).output_label, 'No screen')
	assert.equal(values(normalize({ ...example, loading: true })).document_label, 'Loading…')
})

test('timer formatting and countdown thresholds', () => {
	assert.equal(formatClock(59), '00:59')
	assert.equal(formatClock(3600), '1:00:00')
	assert.equal(formatClock(null), '--:--')
	assert.deepEqual(timeParts(90061), { hh: '25', mm: '01', ss: '01' })
	const countdown = normalize({ ...example, timerSeconds: 300 })
	assert.ok(countdownBelow(countdown, 300))
	assert.ok(!countdownBelow(countdown, 299))
	assert.ok(!countdownBelow(normalize({ ...example, timerMode: 'elapsed', timerSeconds: 0 }), 300))
	assert.ok(!countdownBelow(null, 300))
	const states = (patch) => values(normalize({ ...example, ...patch })).timer_state_label
	assert.equal(states({ timerRunning: false, timerWaiting: true }), 'Ready')
	assert.equal(states({ timerRunning: false, timerSeconds: 0 }), 'Time up')
	assert.equal(states({ timerRunning: false, timerMode: 'elapsed' }), 'Ⅱ Paused')
})

test('document labels drop the PDF extension and shorten', () => {
	assert.equal(documentLabel('Annual general meeting final v3.pdf'), 'Annual general me…')
	assert.equal(documentLabel('Photos'), 'Photos')
	assert.equal(documentLabel(''), 'No document')
})
