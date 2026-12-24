<script lang="ts">
	import BlendCursor from '../lib/components/BlendCursor.svelte';
	import BrandMark from '../lib/components/BrandMark.svelte';
	import LoginCard from '../lib/components/LoginCard.svelte';
</script>

<svelte:head>
	<title>登录 · SCS Student Course System</title>
	<meta
		name="description"
		content="登录 SCS（Student Course System）学生课程系统，进入课程、选课、成绩与教学分析工作区。"
	/>
</svelte:head>

<main class="relative min-h-screen overflow-hidden bg-midnight text-foreground">
	<div class="page-aura pointer-events-none absolute inset-0" aria-hidden="true"></div>
	<div class="page-grid pointer-events-none absolute inset-0" aria-hidden="true"></div>

	<div
		class="relative z-10 mx-auto grid min-h-screen w-full max-w-[1440px] lg:grid-cols-[minmax(0,1fr)_minmax(460px,0.9fr)]"
	>
		<section
			class="relative flex flex-col px-6 pt-8 pb-10 sm:px-10 lg:px-12 lg:pt-12 lg:pb-12 xl:px-20"
		>
			<div
				class="pointer-events-none absolute -bottom-44 -left-48 hidden h-[30rem] w-[30rem] rounded-full border border-line/60 lg:block"
				aria-hidden="true"
			></div>
			<div
				class="pointer-events-none absolute -bottom-24 -left-28 hidden h-[20rem] w-[20rem] rounded-full border border-primary/30 lg:block"
				aria-hidden="true"
			></div>

			<header class="relative z-10">
				<div class="w-fit" data-blend-cursor-area data-blend-cursor-static>
					<BrandMark />
				</div>
			</header>

			<div class="relative z-10 flex flex-1 flex-col justify-center py-12 sm:py-16 lg:py-10">
				<div class="max-w-2xl" data-blend-cursor-area>
					<h1
						class="text-3xl leading-[1.2] font-semibold tracking-[-0.03em] text-balance text-foreground sm:text-5xl xl:text-6xl"
					>
						学生课程管理系统
					</h1>

					<p class="mt-6 max-w-xl text-base leading-7 text-muted sm:text-[17px] sm:leading-8">
						用于课程、选课、成绩与教学分析管理。
					</p>

					<ul class="mt-8 hidden flex-wrap gap-x-7 gap-y-3 text-sm text-muted sm:flex">
						<li class="flex items-center gap-2">
							<span class="h-px w-4 bg-accent"></span>
							课程与选课
						</li>
						<li class="flex items-center gap-2">
							<span class="h-px w-4 bg-accent"></span>
							成绩与留痕
						</li>
						<li class="flex items-center gap-2">
							<span class="h-px w-4 bg-accent"></span>
							教学数据分析
						</li>
					</ul>
				</div>
			</div>

			<div
				class="relative z-10 hidden items-center justify-between gap-4 text-[11px] font-medium text-muted/50 sm:flex"
			>
				<span class="tracking-[0.06em]">© 2026 SCS · 学生课程管理系统</span>
				<span class="tracking-[0.22em] uppercase">SCS / ACCESS</span>
			</div>
		</section>

		<section
			class="flex items-center justify-center border-t border-line/60 px-6 pt-10 pb-12 sm:px-10 lg:border-t-0 lg:border-l lg:px-10 lg:py-12 xl:px-16"
		>
			<div class="w-full max-w-[440px]">
				<LoginCard />
			</div>
		</section>
	</div>
</main>

<!-- Kept outside isolating wrappers so the cursor can blend with the brand and hero copy areas. -->
<BlendCursor />
