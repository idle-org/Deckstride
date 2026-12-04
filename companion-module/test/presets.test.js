import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { presets } from '../src/presets.js'

const main = readFileSync(new URL('../src/main.js', import.meta.url), 'utf8')
const remoteDoc = readFileSync(new URL('../../docs/interfaces/remote-control.md', import.meta.url), 'utf8')
const { structure, definitions } = presets('DS')
const variants = (preset) => (preset.type === 'alternatives' ? preset.variants : [preset])

test('every listed preset exists and every definition is listed once', () => {
	const listed = structure.flatMap((group) => group.definitions)
	assert.equal(new Set(listed).size, listed.length)
	assert.deepEqual([...listed].sort(), Object.keys(definitions).sort())
})

test('presets only use feedbacks, actions and variables the module defines', () => {
	for (const preset of Object.values(definitions).flatMap(variants)) {
		for (const feedback of preset.feedbacks) assert.match(main, new RegExp(`\\b${feedback.feedbackId}: \\{`))
		for (const action of preset.steps.flatMap((step) => step.down))
			assert.match(main, new RegExp(`\\b${action.actionId}: \\{`))
		const text = JSON.stringify(preset)
		for (const [, variable] of text.matchAll(/\$\(DS:(\w+)\)/g)) assert.match(main, new RegExp(`\\b${variable}: '`))
	}
})

test('every control path the module sends is documented by Deckstride', () => {
	const paths = [
		'next',
		'previous',
		'first',
		'last',
		'goto/<n>',
		'annotations/clear',
		'zoom/reset',
		...['toggle', 'on', 'off'].flatMap((mode) => [`blank/${mode}`, `autoplay/${mode}`]),
		...['toggle', 'start', 'pause', 'reset'].map((command) => `timer/${command}`),
	]
	for (const path of paths) {
		const [head, arg] = path.split('/')
		assert.match(main, new RegExp(`['\`]${head}[/'\`]`), path)
		const documented = arg && !arg.startsWith('<') ? `/${arg}` : ''
		assert.ok(remoteDoc.includes(`/control/${head}`) && remoteDoc.includes(documented), path)
	}
})

test('layered elements stay inside the button and clear of the gauge', () => {
	for (const preset of Object.values(definitions)) {
		for (const variant of variants(preset).filter((v) => v.type === 'layered')) {
			const byId = Object.fromEntries(variant.elements.map((element) => [element.id, element]))
			for (const element of variant.elements) assert.ok(element.y + element.height <= 100, element.id)
			assert.ok(byId.title.y + byId.title.height <= byId.value.y)
			if (byId.gauge) assert.ok(byId.value.y + byId.value.height <= byId.gauge.y)
			for (const feedback of variant.feedbacks)
				for (const { elementId } of feedback.styleOverrides) assert.ok(byId[elementId], elementId)
		}
	}
})

test('pressable displays carry their command; slide buttons carry theirs', () => {
	const [layered, fallback] = definitions.blank_toggle.variants
	assert.deepEqual(layered.steps[0].down, [{ actionId: 'blank', options: { mode: 'toggle' } }])
	assert.deepEqual(fallback.steps[0].down, layered.steps[0].down)
	assert.equal(fallback.style.text, 'Output\n$(DS:output_label)')
	assert.deepEqual(definitions.timer.variants[0].steps[0].down, [{ actionId: 'timer', options: { command: 'toggle' } }])
	assert.equal(definitions.previous_slide.style.text, 'PREV\n◀')
	assert.equal(definitions.next_slide_control.steps[0].down[0].actionId, 'next_slide')
	assert.deepEqual(definitions.goto_slide.steps[0].down[0], { actionId: 'goto_slide', options: { slide: 1 } })
	assert.deepEqual(definitions.blank_on.steps[0].down[0], { actionId: 'blank', options: { mode: 'on' } })
	assert.deepEqual(definitions.slide_counter.variants[0].elements.at(-1).value, {
		isExpression: true,
		value: '$(DS:slide_progress)',
	})
})
