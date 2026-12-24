<script lang="ts">
	let {
		bands,
		title = '成绩分布'
	}: {
		bands: { label: string; count: number; color?: string }[];
		title?: string;
	} = $props();

	const colors = ['#a78bfa', '#818cf8', '#60a5fa', '#34d399', '#fb7185'];
	const total = $derived(bands.reduce((sum, band) => sum + band.count, 0));
	const max = $derived(Math.max(1, ...bands.map((band) => band.count)));
	const colored = $derived(
		bands.map((band, index) => ({
			...band,
			color: band.color ?? colors[index % colors.length]
		}))
	);
	const gradient = $derived.by(() => {
		if (total === 0) return 'conic-gradient(#2a1d33 0 100%)';
		let cursor = 0;
		return `conic-gradient(${colored
			.map((band) => {
				const start = cursor;
				cursor += (band.count / total) * 100;
				return `${band.color} ${start}% ${cursor}%`;
			})
			.join(', ')})`;
	});
</script>

<section class="rounded-2xl border border-line/60 bg-midnight/30 p-4">
	<div class="flex flex-wrap items-center justify-between gap-2">
		<h3 class="text-sm font-semibold text-foreground">{title}</h3>
		<span class="text-xs text-muted">已出成绩 {total} 人</span>
	</div>

	<div class="mt-4 grid gap-5 sm:grid-cols-[1fr_150px] sm:items-center">
		<div class="space-y-3">
			{#each colored as band (band.label)}
				<div class="grid grid-cols-[68px_1fr_40px] items-center gap-2">
					<span class="text-xs text-muted">{band.label}</span>
					<span class="h-2.5 overflow-hidden rounded-full bg-midnight">
						<span
							class="block h-full rounded-full transition-[width]"
							style:width={`${(band.count / max) * 100}%`}
							style:background-color={band.color}
						></span>
					</span>
					<span class="text-right text-xs font-medium text-foreground tabular-nums">
						{band.count}
					</span>
				</div>
			{/each}
		</div>

		<div class="flex flex-col items-center gap-3">
			<div class="relative h-28 w-28 rounded-full" style:background={gradient} aria-hidden="true">
				<div
					class="absolute inset-[22%] flex flex-col items-center justify-center rounded-full bg-surface text-center"
				>
					<span class="text-xl font-semibold text-foreground tabular-nums">{total}</span>
					<span class="text-[10px] text-muted">人</span>
				</div>
			</div>
			<div class="flex flex-wrap justify-center gap-x-3 gap-y-1">
				{#each colored as band (band.label)}
					<span class="inline-flex items-center gap-1.5 text-[10px] text-muted">
						<span class="h-2 w-2 rounded-full" style:background-color={band.color}></span>
						{band.label}
					</span>
				{/each}
			</div>
		</div>
	</div>
</section>
