<script lang="ts">
	import { onMount } from 'svelte';

	const DESKTOP_QUERY = '(hover: hover) and (pointer: fine)';
	const REDUCED_MOTION_QUERY = '(prefers-reduced-motion: reduce)';
	const INTERACTIVE_SELECTOR = 'a, button';
	const BASE_SIZE = 88;
	const HOVER_SCALE = 1.45;
	const LERP_FACTOR = 0.18;
	const POSITION_EPSILON = 0.1;
	const SCALE_EPSILON = 0.001;

	let cursor: HTMLDivElement | undefined;
	let enabled = $state(false);
	let visible = $state(false);

	onMount(() => {
		const desktopQuery = window.matchMedia(DESKTOP_QUERY);
		const reducedMotionQuery = window.matchMedia(REDUCED_MOTION_QUERY);

		let listening = false;
		let rafId: number | null = null;
		let hasPointer = false;
		let currentX = 0;
		let currentY = 0;
		let targetX = 0;
		let targetY = 0;
		let currentScale = 1;
		let targetScale = 1;

		const render = () => {
			if (!cursor) return;
			const offset = BASE_SIZE / 2;
			cursor.style.transform = `translate3d(${currentX - offset}px, ${currentY - offset}px, 0) scale(${currentScale})`;
		};

		const step = () => {
			currentX += (targetX - currentX) * LERP_FACTOR;
			currentY += (targetY - currentY) * LERP_FACTOR;
			currentScale += (targetScale - currentScale) * LERP_FACTOR;

			if (Math.abs(targetX - currentX) < POSITION_EPSILON) currentX = targetX;
			if (Math.abs(targetY - currentY) < POSITION_EPSILON) currentY = targetY;
			if (Math.abs(targetScale - currentScale) < SCALE_EPSILON) currentScale = targetScale;

			render();

			const settled = currentX === targetX && currentY === targetY && currentScale === targetScale;
			rafId = settled ? null : requestAnimationFrame(step);
		};

		const schedule = () => {
			if (rafId === null) {
				rafId = requestAnimationFrame(step);
			}
		};

		const stopAnimation = () => {
			if (rafId !== null) {
				cancelAnimationFrame(rafId);
				rafId = null;
			}
		};

		const onPointerMove = (event: PointerEvent) => {
			if (event.pointerType !== 'mouse') return;

			if (!hasPointer || !visible) {
				hasPointer = true;
				currentX = targetX = event.clientX;
				currentY = targetY = event.clientY;
				currentScale = targetScale;
				render();
				visible = true;
				return;
			}

			targetX = event.clientX;
			targetY = event.clientY;
			schedule();
		};

		const onPointerOver = (event: PointerEvent) => {
			if (event.pointerType !== 'mouse') return;

			const target = event.target;
			const interactive =
				target instanceof Element && target.closest(INTERACTIVE_SELECTOR) !== null;
			const nextScale = interactive ? HOVER_SCALE : 1;

			if (nextScale !== targetScale) {
				targetScale = nextScale;
				if (visible) schedule();
			}
		};

		const onMouseLeave = () => {
			visible = false;
			stopAnimation();
		};

		const enable = () => {
			if (listening) return;
			listening = true;
			enabled = true;
			window.addEventListener('pointermove', onPointerMove, { passive: true });
			document.addEventListener('pointerover', onPointerOver, { passive: true });
			document.documentElement.addEventListener('mouseleave', onMouseLeave);
		};

		const disable = () => {
			if (!listening) return;
			listening = false;
			window.removeEventListener('pointermove', onPointerMove);
			document.removeEventListener('pointerover', onPointerOver);
			document.documentElement.removeEventListener('mouseleave', onMouseLeave);
			stopAnimation();
			hasPointer = false;
			visible = false;
			enabled = false;
			currentScale = 1;
			targetScale = 1;
		};

		const sync = () => {
			if (desktopQuery.matches && !reducedMotionQuery.matches) {
				enable();
			} else {
				disable();
			}
		};

		sync();
		desktopQuery.addEventListener('change', sync);
		reducedMotionQuery.addEventListener('change', sync);

		return () => {
			desktopQuery.removeEventListener('change', sync);
			reducedMotionQuery.removeEventListener('change', sync);
			disable();
		};
	});
</script>

<div
	bind:this={cursor}
	class={{ 'blend-cursor': true, 'is-enabled': enabled, 'is-visible': visible }}
	style:width={`${BASE_SIZE}px`}
	style:height={`${BASE_SIZE}px`}
	aria-hidden="true"
></div>

<style>
	.blend-cursor {
		position: fixed;
		top: 0;
		left: 0;
		z-index: 9999;
		display: none;
		border-radius: 9999px;
		background-color: var(--color-cursor);
		mix-blend-mode: difference;
		opacity: 0;
		pointer-events: none;
		transition: opacity 220ms ease;
		will-change: transform;
	}

	.blend-cursor.is-enabled {
		display: block;
	}

	.blend-cursor.is-visible {
		opacity: 1;
	}

	@media (prefers-reduced-motion: reduce) {
		.blend-cursor {
			display: none;
		}
	}
</style>
