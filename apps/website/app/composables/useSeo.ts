export const site = 'https://nevernap.app'

export const address = (path: string) => site + path.replace(/\/*$/, '/')

export function useSeo(title: string, description: string, graph: object[] = []) {
  useSeoMeta({ title, description, ogTitle: title, ogDescription: description, twitterTitle: title, twitterDescription: description })
  if (graph.length) useHead({ script: [{ type: 'application/ld+json', innerHTML: JSON.stringify({ '@context': 'https://schema.org', '@graph': graph }) }] })
}

export const breadcrumbs = (...trail: [name: string, path: string][]) => ({
  '@type': 'BreadcrumbList',
  itemListElement: [['NeverNap', '/'] as const, ...trail].map(([name, path], index) => ({ '@type': 'ListItem', position: index + 1, name, item: address(path) })),
})
