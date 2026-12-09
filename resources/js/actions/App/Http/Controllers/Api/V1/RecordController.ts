import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../../../../../wayfinder'
/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/leads'
*/
const indexb9fd48bf209e89a7a85f5bc9c57863e6 = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: indexb9fd48bf209e89a7a85f5bc9c57863e6.url(options),
    method: 'get',
})

indexb9fd48bf209e89a7a85f5bc9c57863e6.definition = {
    methods: ["get","head"],
    url: '/api/v1/leads',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/leads'
*/
indexb9fd48bf209e89a7a85f5bc9c57863e6.url = (options?: RouteQueryOptions) => {
    return indexb9fd48bf209e89a7a85f5bc9c57863e6.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/leads'
*/
indexb9fd48bf209e89a7a85f5bc9c57863e6.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: indexb9fd48bf209e89a7a85f5bc9c57863e6.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/leads'
*/
indexb9fd48bf209e89a7a85f5bc9c57863e6.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: indexb9fd48bf209e89a7a85f5bc9c57863e6.url(options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/leads'
*/
const indexb9fd48bf209e89a7a85f5bc9c57863e6Form = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: indexb9fd48bf209e89a7a85f5bc9c57863e6.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/leads'
*/
indexb9fd48bf209e89a7a85f5bc9c57863e6Form.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: indexb9fd48bf209e89a7a85f5bc9c57863e6.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/leads'
*/
indexb9fd48bf209e89a7a85f5bc9c57863e6Form.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: indexb9fd48bf209e89a7a85f5bc9c57863e6.url({
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

indexb9fd48bf209e89a7a85f5bc9c57863e6.form = indexb9fd48bf209e89a7a85f5bc9c57863e6Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contacts'
*/
const index7bfa600b26bc487b4617d473ab794470 = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index7bfa600b26bc487b4617d473ab794470.url(options),
    method: 'get',
})

index7bfa600b26bc487b4617d473ab794470.definition = {
    methods: ["get","head"],
    url: '/api/v1/contacts',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contacts'
*/
index7bfa600b26bc487b4617d473ab794470.url = (options?: RouteQueryOptions) => {
    return index7bfa600b26bc487b4617d473ab794470.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contacts'
*/
index7bfa600b26bc487b4617d473ab794470.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index7bfa600b26bc487b4617d473ab794470.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contacts'
*/
index7bfa600b26bc487b4617d473ab794470.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index7bfa600b26bc487b4617d473ab794470.url(options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contacts'
*/
const index7bfa600b26bc487b4617d473ab794470Form = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index7bfa600b26bc487b4617d473ab794470.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contacts'
*/
index7bfa600b26bc487b4617d473ab794470Form.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index7bfa600b26bc487b4617d473ab794470.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contacts'
*/
index7bfa600b26bc487b4617d473ab794470Form.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index7bfa600b26bc487b4617d473ab794470.url({
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

index7bfa600b26bc487b4617d473ab794470.form = index7bfa600b26bc487b4617d473ab794470Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/accounts'
*/
const indexda27066cc4159d57a98257f8c0e371f1 = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: indexda27066cc4159d57a98257f8c0e371f1.url(options),
    method: 'get',
})

indexda27066cc4159d57a98257f8c0e371f1.definition = {
    methods: ["get","head"],
    url: '/api/v1/accounts',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/accounts'
*/
indexda27066cc4159d57a98257f8c0e371f1.url = (options?: RouteQueryOptions) => {
    return indexda27066cc4159d57a98257f8c0e371f1.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/accounts'
*/
indexda27066cc4159d57a98257f8c0e371f1.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: indexda27066cc4159d57a98257f8c0e371f1.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/accounts'
*/
indexda27066cc4159d57a98257f8c0e371f1.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: indexda27066cc4159d57a98257f8c0e371f1.url(options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/accounts'
*/
const indexda27066cc4159d57a98257f8c0e371f1Form = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: indexda27066cc4159d57a98257f8c0e371f1.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/accounts'
*/
indexda27066cc4159d57a98257f8c0e371f1Form.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: indexda27066cc4159d57a98257f8c0e371f1.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/accounts'
*/
indexda27066cc4159d57a98257f8c0e371f1Form.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: indexda27066cc4159d57a98257f8c0e371f1.url({
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

indexda27066cc4159d57a98257f8c0e371f1.form = indexda27066cc4159d57a98257f8c0e371f1Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/deals'
*/
const indexd7d055eff93d024638b215b896d6d044 = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: indexd7d055eff93d024638b215b896d6d044.url(options),
    method: 'get',
})

indexd7d055eff93d024638b215b896d6d044.definition = {
    methods: ["get","head"],
    url: '/api/v1/deals',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/deals'
*/
indexd7d055eff93d024638b215b896d6d044.url = (options?: RouteQueryOptions) => {
    return indexd7d055eff93d024638b215b896d6d044.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/deals'
*/
indexd7d055eff93d024638b215b896d6d044.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: indexd7d055eff93d024638b215b896d6d044.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/deals'
*/
indexd7d055eff93d024638b215b896d6d044.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: indexd7d055eff93d024638b215b896d6d044.url(options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/deals'
*/
const indexd7d055eff93d024638b215b896d6d044Form = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: indexd7d055eff93d024638b215b896d6d044.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/deals'
*/
indexd7d055eff93d024638b215b896d6d044Form.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: indexd7d055eff93d024638b215b896d6d044.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/deals'
*/
indexd7d055eff93d024638b215b896d6d044Form.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: indexd7d055eff93d024638b215b896d6d044.url({
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

indexd7d055eff93d024638b215b896d6d044.form = indexd7d055eff93d024638b215b896d6d044Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/cases'
*/
const index4986cf5cdcff147d4cf4e753b8b36d6c = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index4986cf5cdcff147d4cf4e753b8b36d6c.url(options),
    method: 'get',
})

index4986cf5cdcff147d4cf4e753b8b36d6c.definition = {
    methods: ["get","head"],
    url: '/api/v1/cases',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/cases'
*/
index4986cf5cdcff147d4cf4e753b8b36d6c.url = (options?: RouteQueryOptions) => {
    return index4986cf5cdcff147d4cf4e753b8b36d6c.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/cases'
*/
index4986cf5cdcff147d4cf4e753b8b36d6c.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index4986cf5cdcff147d4cf4e753b8b36d6c.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/cases'
*/
index4986cf5cdcff147d4cf4e753b8b36d6c.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index4986cf5cdcff147d4cf4e753b8b36d6c.url(options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/cases'
*/
const index4986cf5cdcff147d4cf4e753b8b36d6cForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index4986cf5cdcff147d4cf4e753b8b36d6c.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/cases'
*/
index4986cf5cdcff147d4cf4e753b8b36d6cForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index4986cf5cdcff147d4cf4e753b8b36d6c.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/cases'
*/
index4986cf5cdcff147d4cf4e753b8b36d6cForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index4986cf5cdcff147d4cf4e753b8b36d6c.url({
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

index4986cf5cdcff147d4cf4e753b8b36d6c.form = index4986cf5cdcff147d4cf4e753b8b36d6cForm
/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
*/
const indexad699d791d415b45ae6ef8543c464b23 = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: indexad699d791d415b45ae6ef8543c464b23.url(options),
    method: 'get',
})

indexad699d791d415b45ae6ef8543c464b23.definition = {
    methods: ["get","head"],
    url: '/api/v1/contracts',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
*/
indexad699d791d415b45ae6ef8543c464b23.url = (options?: RouteQueryOptions) => {
    return indexad699d791d415b45ae6ef8543c464b23.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
*/
indexad699d791d415b45ae6ef8543c464b23.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: indexad699d791d415b45ae6ef8543c464b23.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
*/
indexad699d791d415b45ae6ef8543c464b23.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: indexad699d791d415b45ae6ef8543c464b23.url(options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
*/
const indexad699d791d415b45ae6ef8543c464b23Form = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: indexad699d791d415b45ae6ef8543c464b23.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
*/
indexad699d791d415b45ae6ef8543c464b23Form.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: indexad699d791d415b45ae6ef8543c464b23.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
*/
indexad699d791d415b45ae6ef8543c464b23Form.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: indexad699d791d415b45ae6ef8543c464b23.url({
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

indexad699d791d415b45ae6ef8543c464b23.form = indexad699d791d415b45ae6ef8543c464b23Form

/**
* Multiple routes resolve to \App\Http\Controllers\Api\V1\RecordController::index, so this export is a
* dictionary keyed by URI rather than a callable. Call a specific route with `index['<uri>'](...)`,
* or import the route by name from your generated `routes/` directory.
*/
export const index = {
    '/api/v1/leads': indexb9fd48bf209e89a7a85f5bc9c57863e6,
    '/api/v1/contacts': index7bfa600b26bc487b4617d473ab794470,
    '/api/v1/accounts': indexda27066cc4159d57a98257f8c0e371f1,
    '/api/v1/deals': indexd7d055eff93d024638b215b896d6d044,
    '/api/v1/cases': index4986cf5cdcff147d4cf4e753b8b36d6c,
    '/api/v1/contracts': indexad699d791d415b45ae6ef8543c464b23,
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/leads/{lead}'
*/
const show3184ecb3f5389c8bd3f51076dce68d82 = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show3184ecb3f5389c8bd3f51076dce68d82.url(args, options),
    method: 'get',
})

show3184ecb3f5389c8bd3f51076dce68d82.definition = {
    methods: ["get","head"],
    url: '/api/v1/leads/{lead}',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/leads/{lead}'
*/
show3184ecb3f5389c8bd3f51076dce68d82.url = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { lead: args }
    }

    if (Array.isArray(args)) {
        args = {
            lead: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        lead: args.lead,
    }

    return show3184ecb3f5389c8bd3f51076dce68d82.definition.url
            .replace('{lead}', parsedArgs.lead.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/leads/{lead}'
*/
show3184ecb3f5389c8bd3f51076dce68d82.get = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show3184ecb3f5389c8bd3f51076dce68d82.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/leads/{lead}'
*/
show3184ecb3f5389c8bd3f51076dce68d82.head = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: show3184ecb3f5389c8bd3f51076dce68d82.url(args, options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/leads/{lead}'
*/
const show3184ecb3f5389c8bd3f51076dce68d82Form = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show3184ecb3f5389c8bd3f51076dce68d82.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/leads/{lead}'
*/
show3184ecb3f5389c8bd3f51076dce68d82Form.get = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show3184ecb3f5389c8bd3f51076dce68d82.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/leads/{lead}'
*/
show3184ecb3f5389c8bd3f51076dce68d82Form.head = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show3184ecb3f5389c8bd3f51076dce68d82.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

show3184ecb3f5389c8bd3f51076dce68d82.form = show3184ecb3f5389c8bd3f51076dce68d82Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contacts/{contact}'
*/
const show27e403e2f335e8ff023e904ffe866207 = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show27e403e2f335e8ff023e904ffe866207.url(args, options),
    method: 'get',
})

show27e403e2f335e8ff023e904ffe866207.definition = {
    methods: ["get","head"],
    url: '/api/v1/contacts/{contact}',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contacts/{contact}'
*/
show27e403e2f335e8ff023e904ffe866207.url = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { contact: args }
    }

    if (Array.isArray(args)) {
        args = {
            contact: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        contact: args.contact,
    }

    return show27e403e2f335e8ff023e904ffe866207.definition.url
            .replace('{contact}', parsedArgs.contact.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contacts/{contact}'
*/
show27e403e2f335e8ff023e904ffe866207.get = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show27e403e2f335e8ff023e904ffe866207.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contacts/{contact}'
*/
show27e403e2f335e8ff023e904ffe866207.head = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: show27e403e2f335e8ff023e904ffe866207.url(args, options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contacts/{contact}'
*/
const show27e403e2f335e8ff023e904ffe866207Form = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show27e403e2f335e8ff023e904ffe866207.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contacts/{contact}'
*/
show27e403e2f335e8ff023e904ffe866207Form.get = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show27e403e2f335e8ff023e904ffe866207.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contacts/{contact}'
*/
show27e403e2f335e8ff023e904ffe866207Form.head = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show27e403e2f335e8ff023e904ffe866207.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

show27e403e2f335e8ff023e904ffe866207.form = show27e403e2f335e8ff023e904ffe866207Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/accounts/{account}'
*/
const show1e0f65e6e9e7faa6f6717a983c587e07 = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show1e0f65e6e9e7faa6f6717a983c587e07.url(args, options),
    method: 'get',
})

show1e0f65e6e9e7faa6f6717a983c587e07.definition = {
    methods: ["get","head"],
    url: '/api/v1/accounts/{account}',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/accounts/{account}'
*/
show1e0f65e6e9e7faa6f6717a983c587e07.url = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { account: args }
    }

    if (Array.isArray(args)) {
        args = {
            account: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        account: args.account,
    }

    return show1e0f65e6e9e7faa6f6717a983c587e07.definition.url
            .replace('{account}', parsedArgs.account.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/accounts/{account}'
*/
show1e0f65e6e9e7faa6f6717a983c587e07.get = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show1e0f65e6e9e7faa6f6717a983c587e07.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/accounts/{account}'
*/
show1e0f65e6e9e7faa6f6717a983c587e07.head = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: show1e0f65e6e9e7faa6f6717a983c587e07.url(args, options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/accounts/{account}'
*/
const show1e0f65e6e9e7faa6f6717a983c587e07Form = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show1e0f65e6e9e7faa6f6717a983c587e07.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/accounts/{account}'
*/
show1e0f65e6e9e7faa6f6717a983c587e07Form.get = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show1e0f65e6e9e7faa6f6717a983c587e07.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/accounts/{account}'
*/
show1e0f65e6e9e7faa6f6717a983c587e07Form.head = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show1e0f65e6e9e7faa6f6717a983c587e07.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

show1e0f65e6e9e7faa6f6717a983c587e07.form = show1e0f65e6e9e7faa6f6717a983c587e07Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/deals/{deal}'
*/
const show3fadfbf82439acabbe6cf1bd28448fe6 = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show3fadfbf82439acabbe6cf1bd28448fe6.url(args, options),
    method: 'get',
})

show3fadfbf82439acabbe6cf1bd28448fe6.definition = {
    methods: ["get","head"],
    url: '/api/v1/deals/{deal}',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/deals/{deal}'
*/
show3fadfbf82439acabbe6cf1bd28448fe6.url = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { deal: args }
    }

    if (Array.isArray(args)) {
        args = {
            deal: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        deal: args.deal,
    }

    return show3fadfbf82439acabbe6cf1bd28448fe6.definition.url
            .replace('{deal}', parsedArgs.deal.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/deals/{deal}'
*/
show3fadfbf82439acabbe6cf1bd28448fe6.get = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show3fadfbf82439acabbe6cf1bd28448fe6.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/deals/{deal}'
*/
show3fadfbf82439acabbe6cf1bd28448fe6.head = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: show3fadfbf82439acabbe6cf1bd28448fe6.url(args, options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/deals/{deal}'
*/
const show3fadfbf82439acabbe6cf1bd28448fe6Form = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show3fadfbf82439acabbe6cf1bd28448fe6.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/deals/{deal}'
*/
show3fadfbf82439acabbe6cf1bd28448fe6Form.get = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show3fadfbf82439acabbe6cf1bd28448fe6.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/deals/{deal}'
*/
show3fadfbf82439acabbe6cf1bd28448fe6Form.head = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show3fadfbf82439acabbe6cf1bd28448fe6.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

show3fadfbf82439acabbe6cf1bd28448fe6.form = show3fadfbf82439acabbe6cf1bd28448fe6Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/cases/{case}'
*/
const showcf4393b1ce17a3a345cbac2875221a1f = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: showcf4393b1ce17a3a345cbac2875221a1f.url(args, options),
    method: 'get',
})

showcf4393b1ce17a3a345cbac2875221a1f.definition = {
    methods: ["get","head"],
    url: '/api/v1/cases/{case}',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/cases/{case}'
*/
showcf4393b1ce17a3a345cbac2875221a1f.url = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { case: args }
    }

    if (Array.isArray(args)) {
        args = {
            case: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        case: args.case,
    }

    return showcf4393b1ce17a3a345cbac2875221a1f.definition.url
            .replace('{case}', parsedArgs.case.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/cases/{case}'
*/
showcf4393b1ce17a3a345cbac2875221a1f.get = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: showcf4393b1ce17a3a345cbac2875221a1f.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/cases/{case}'
*/
showcf4393b1ce17a3a345cbac2875221a1f.head = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: showcf4393b1ce17a3a345cbac2875221a1f.url(args, options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/cases/{case}'
*/
const showcf4393b1ce17a3a345cbac2875221a1fForm = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: showcf4393b1ce17a3a345cbac2875221a1f.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/cases/{case}'
*/
showcf4393b1ce17a3a345cbac2875221a1fForm.get = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: showcf4393b1ce17a3a345cbac2875221a1f.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/cases/{case}'
*/
showcf4393b1ce17a3a345cbac2875221a1fForm.head = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: showcf4393b1ce17a3a345cbac2875221a1f.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

showcf4393b1ce17a3a345cbac2875221a1f.form = showcf4393b1ce17a3a345cbac2875221a1fForm
/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
const show1fde92017f9cc32acc5d5d7026d0c655 = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show1fde92017f9cc32acc5d5d7026d0c655.url(args, options),
    method: 'get',
})

show1fde92017f9cc32acc5d5d7026d0c655.definition = {
    methods: ["get","head"],
    url: '/api/v1/contracts/{contract}',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
show1fde92017f9cc32acc5d5d7026d0c655.url = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { contract: args }
    }

    if (Array.isArray(args)) {
        args = {
            contract: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        contract: args.contract,
    }

    return show1fde92017f9cc32acc5d5d7026d0c655.definition.url
            .replace('{contract}', parsedArgs.contract.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
show1fde92017f9cc32acc5d5d7026d0c655.get = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show1fde92017f9cc32acc5d5d7026d0c655.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
show1fde92017f9cc32acc5d5d7026d0c655.head = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: show1fde92017f9cc32acc5d5d7026d0c655.url(args, options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
const show1fde92017f9cc32acc5d5d7026d0c655Form = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show1fde92017f9cc32acc5d5d7026d0c655.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
show1fde92017f9cc32acc5d5d7026d0c655Form.get = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show1fde92017f9cc32acc5d5d7026d0c655.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
show1fde92017f9cc32acc5d5d7026d0c655Form.head = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show1fde92017f9cc32acc5d5d7026d0c655.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

show1fde92017f9cc32acc5d5d7026d0c655.form = show1fde92017f9cc32acc5d5d7026d0c655Form

/**
* Multiple routes resolve to \App\Http\Controllers\Api\V1\RecordController::show, so this export is a
* dictionary keyed by URI rather than a callable. Call a specific route with `show['<uri>'](...)`,
* or import the route by name from your generated `routes/` directory.
*/
export const show = {
    '/api/v1/leads/{lead}': show3184ecb3f5389c8bd3f51076dce68d82,
    '/api/v1/contacts/{contact}': show27e403e2f335e8ff023e904ffe866207,
    '/api/v1/accounts/{account}': show1e0f65e6e9e7faa6f6717a983c587e07,
    '/api/v1/deals/{deal}': show3fadfbf82439acabbe6cf1bd28448fe6,
    '/api/v1/cases/{case}': showcf4393b1ce17a3a345cbac2875221a1f,
    '/api/v1/contracts/{contract}': show1fde92017f9cc32acc5d5d7026d0c655,
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/leads'
*/
const storeb9fd48bf209e89a7a85f5bc9c57863e6 = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: storeb9fd48bf209e89a7a85f5bc9c57863e6.url(options),
    method: 'post',
})

storeb9fd48bf209e89a7a85f5bc9c57863e6.definition = {
    methods: ["post"],
    url: '/api/v1/leads',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/leads'
*/
storeb9fd48bf209e89a7a85f5bc9c57863e6.url = (options?: RouteQueryOptions) => {
    return storeb9fd48bf209e89a7a85f5bc9c57863e6.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/leads'
*/
storeb9fd48bf209e89a7a85f5bc9c57863e6.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: storeb9fd48bf209e89a7a85f5bc9c57863e6.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/leads'
*/
const storeb9fd48bf209e89a7a85f5bc9c57863e6Form = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: storeb9fd48bf209e89a7a85f5bc9c57863e6.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/leads'
*/
storeb9fd48bf209e89a7a85f5bc9c57863e6Form.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: storeb9fd48bf209e89a7a85f5bc9c57863e6.url(options),
    method: 'post',
})

storeb9fd48bf209e89a7a85f5bc9c57863e6.form = storeb9fd48bf209e89a7a85f5bc9c57863e6Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contacts'
*/
const store7bfa600b26bc487b4617d473ab794470 = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store7bfa600b26bc487b4617d473ab794470.url(options),
    method: 'post',
})

store7bfa600b26bc487b4617d473ab794470.definition = {
    methods: ["post"],
    url: '/api/v1/contacts',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contacts'
*/
store7bfa600b26bc487b4617d473ab794470.url = (options?: RouteQueryOptions) => {
    return store7bfa600b26bc487b4617d473ab794470.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contacts'
*/
store7bfa600b26bc487b4617d473ab794470.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store7bfa600b26bc487b4617d473ab794470.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contacts'
*/
const store7bfa600b26bc487b4617d473ab794470Form = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store7bfa600b26bc487b4617d473ab794470.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contacts'
*/
store7bfa600b26bc487b4617d473ab794470Form.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store7bfa600b26bc487b4617d473ab794470.url(options),
    method: 'post',
})

store7bfa600b26bc487b4617d473ab794470.form = store7bfa600b26bc487b4617d473ab794470Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/accounts'
*/
const storeda27066cc4159d57a98257f8c0e371f1 = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: storeda27066cc4159d57a98257f8c0e371f1.url(options),
    method: 'post',
})

storeda27066cc4159d57a98257f8c0e371f1.definition = {
    methods: ["post"],
    url: '/api/v1/accounts',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/accounts'
*/
storeda27066cc4159d57a98257f8c0e371f1.url = (options?: RouteQueryOptions) => {
    return storeda27066cc4159d57a98257f8c0e371f1.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/accounts'
*/
storeda27066cc4159d57a98257f8c0e371f1.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: storeda27066cc4159d57a98257f8c0e371f1.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/accounts'
*/
const storeda27066cc4159d57a98257f8c0e371f1Form = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: storeda27066cc4159d57a98257f8c0e371f1.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/accounts'
*/
storeda27066cc4159d57a98257f8c0e371f1Form.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: storeda27066cc4159d57a98257f8c0e371f1.url(options),
    method: 'post',
})

storeda27066cc4159d57a98257f8c0e371f1.form = storeda27066cc4159d57a98257f8c0e371f1Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/deals'
*/
const stored7d055eff93d024638b215b896d6d044 = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: stored7d055eff93d024638b215b896d6d044.url(options),
    method: 'post',
})

stored7d055eff93d024638b215b896d6d044.definition = {
    methods: ["post"],
    url: '/api/v1/deals',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/deals'
*/
stored7d055eff93d024638b215b896d6d044.url = (options?: RouteQueryOptions) => {
    return stored7d055eff93d024638b215b896d6d044.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/deals'
*/
stored7d055eff93d024638b215b896d6d044.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: stored7d055eff93d024638b215b896d6d044.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/deals'
*/
const stored7d055eff93d024638b215b896d6d044Form = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: stored7d055eff93d024638b215b896d6d044.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/deals'
*/
stored7d055eff93d024638b215b896d6d044Form.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: stored7d055eff93d024638b215b896d6d044.url(options),
    method: 'post',
})

stored7d055eff93d024638b215b896d6d044.form = stored7d055eff93d024638b215b896d6d044Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/cases'
*/
const store4986cf5cdcff147d4cf4e753b8b36d6c = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store4986cf5cdcff147d4cf4e753b8b36d6c.url(options),
    method: 'post',
})

store4986cf5cdcff147d4cf4e753b8b36d6c.definition = {
    methods: ["post"],
    url: '/api/v1/cases',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/cases'
*/
store4986cf5cdcff147d4cf4e753b8b36d6c.url = (options?: RouteQueryOptions) => {
    return store4986cf5cdcff147d4cf4e753b8b36d6c.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/cases'
*/
store4986cf5cdcff147d4cf4e753b8b36d6c.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store4986cf5cdcff147d4cf4e753b8b36d6c.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/cases'
*/
const store4986cf5cdcff147d4cf4e753b8b36d6cForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store4986cf5cdcff147d4cf4e753b8b36d6c.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/cases'
*/
store4986cf5cdcff147d4cf4e753b8b36d6cForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store4986cf5cdcff147d4cf4e753b8b36d6c.url(options),
    method: 'post',
})

store4986cf5cdcff147d4cf4e753b8b36d6c.form = store4986cf5cdcff147d4cf4e753b8b36d6cForm
/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contracts'
*/
const storead699d791d415b45ae6ef8543c464b23 = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: storead699d791d415b45ae6ef8543c464b23.url(options),
    method: 'post',
})

storead699d791d415b45ae6ef8543c464b23.definition = {
    methods: ["post"],
    url: '/api/v1/contracts',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contracts'
*/
storead699d791d415b45ae6ef8543c464b23.url = (options?: RouteQueryOptions) => {
    return storead699d791d415b45ae6ef8543c464b23.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contracts'
*/
storead699d791d415b45ae6ef8543c464b23.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: storead699d791d415b45ae6ef8543c464b23.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contracts'
*/
const storead699d791d415b45ae6ef8543c464b23Form = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: storead699d791d415b45ae6ef8543c464b23.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contracts'
*/
storead699d791d415b45ae6ef8543c464b23Form.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: storead699d791d415b45ae6ef8543c464b23.url(options),
    method: 'post',
})

storead699d791d415b45ae6ef8543c464b23.form = storead699d791d415b45ae6ef8543c464b23Form

/**
* Multiple routes resolve to \App\Http\Controllers\Api\V1\RecordController::store, so this export is a
* dictionary keyed by URI rather than a callable. Call a specific route with `store['<uri>'](...)`,
* or import the route by name from your generated `routes/` directory.
*/
export const store = {
    '/api/v1/leads': storeb9fd48bf209e89a7a85f5bc9c57863e6,
    '/api/v1/contacts': store7bfa600b26bc487b4617d473ab794470,
    '/api/v1/accounts': storeda27066cc4159d57a98257f8c0e371f1,
    '/api/v1/deals': stored7d055eff93d024638b215b896d6d044,
    '/api/v1/cases': store4986cf5cdcff147d4cf4e753b8b36d6c,
    '/api/v1/contracts': storead699d791d415b45ae6ef8543c464b23,
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/leads/{lead}'
*/
const update3184ecb3f5389c8bd3f51076dce68d82 = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update3184ecb3f5389c8bd3f51076dce68d82.url(args, options),
    method: 'put',
})

update3184ecb3f5389c8bd3f51076dce68d82.definition = {
    methods: ["put","patch"],
    url: '/api/v1/leads/{lead}',
} satisfies RouteDefinition<["put","patch"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/leads/{lead}'
*/
update3184ecb3f5389c8bd3f51076dce68d82.url = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { lead: args }
    }

    if (Array.isArray(args)) {
        args = {
            lead: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        lead: args.lead,
    }

    return update3184ecb3f5389c8bd3f51076dce68d82.definition.url
            .replace('{lead}', parsedArgs.lead.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/leads/{lead}'
*/
update3184ecb3f5389c8bd3f51076dce68d82.put = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update3184ecb3f5389c8bd3f51076dce68d82.url(args, options),
    method: 'put',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/leads/{lead}'
*/
update3184ecb3f5389c8bd3f51076dce68d82.patch = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: update3184ecb3f5389c8bd3f51076dce68d82.url(args, options),
    method: 'patch',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/leads/{lead}'
*/
const update3184ecb3f5389c8bd3f51076dce68d82Form = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update3184ecb3f5389c8bd3f51076dce68d82.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/leads/{lead}'
*/
update3184ecb3f5389c8bd3f51076dce68d82Form.put = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update3184ecb3f5389c8bd3f51076dce68d82.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/leads/{lead}'
*/
update3184ecb3f5389c8bd3f51076dce68d82Form.patch = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update3184ecb3f5389c8bd3f51076dce68d82.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PATCH',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

update3184ecb3f5389c8bd3f51076dce68d82.form = update3184ecb3f5389c8bd3f51076dce68d82Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contacts/{contact}'
*/
const update27e403e2f335e8ff023e904ffe866207 = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update27e403e2f335e8ff023e904ffe866207.url(args, options),
    method: 'put',
})

update27e403e2f335e8ff023e904ffe866207.definition = {
    methods: ["put","patch"],
    url: '/api/v1/contacts/{contact}',
} satisfies RouteDefinition<["put","patch"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contacts/{contact}'
*/
update27e403e2f335e8ff023e904ffe866207.url = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { contact: args }
    }

    if (Array.isArray(args)) {
        args = {
            contact: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        contact: args.contact,
    }

    return update27e403e2f335e8ff023e904ffe866207.definition.url
            .replace('{contact}', parsedArgs.contact.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contacts/{contact}'
*/
update27e403e2f335e8ff023e904ffe866207.put = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update27e403e2f335e8ff023e904ffe866207.url(args, options),
    method: 'put',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contacts/{contact}'
*/
update27e403e2f335e8ff023e904ffe866207.patch = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: update27e403e2f335e8ff023e904ffe866207.url(args, options),
    method: 'patch',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contacts/{contact}'
*/
const update27e403e2f335e8ff023e904ffe866207Form = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update27e403e2f335e8ff023e904ffe866207.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contacts/{contact}'
*/
update27e403e2f335e8ff023e904ffe866207Form.put = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update27e403e2f335e8ff023e904ffe866207.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contacts/{contact}'
*/
update27e403e2f335e8ff023e904ffe866207Form.patch = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update27e403e2f335e8ff023e904ffe866207.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PATCH',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

update27e403e2f335e8ff023e904ffe866207.form = update27e403e2f335e8ff023e904ffe866207Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/accounts/{account}'
*/
const update1e0f65e6e9e7faa6f6717a983c587e07 = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update1e0f65e6e9e7faa6f6717a983c587e07.url(args, options),
    method: 'put',
})

update1e0f65e6e9e7faa6f6717a983c587e07.definition = {
    methods: ["put","patch"],
    url: '/api/v1/accounts/{account}',
} satisfies RouteDefinition<["put","patch"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/accounts/{account}'
*/
update1e0f65e6e9e7faa6f6717a983c587e07.url = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { account: args }
    }

    if (Array.isArray(args)) {
        args = {
            account: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        account: args.account,
    }

    return update1e0f65e6e9e7faa6f6717a983c587e07.definition.url
            .replace('{account}', parsedArgs.account.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/accounts/{account}'
*/
update1e0f65e6e9e7faa6f6717a983c587e07.put = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update1e0f65e6e9e7faa6f6717a983c587e07.url(args, options),
    method: 'put',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/accounts/{account}'
*/
update1e0f65e6e9e7faa6f6717a983c587e07.patch = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: update1e0f65e6e9e7faa6f6717a983c587e07.url(args, options),
    method: 'patch',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/accounts/{account}'
*/
const update1e0f65e6e9e7faa6f6717a983c587e07Form = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update1e0f65e6e9e7faa6f6717a983c587e07.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/accounts/{account}'
*/
update1e0f65e6e9e7faa6f6717a983c587e07Form.put = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update1e0f65e6e9e7faa6f6717a983c587e07.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/accounts/{account}'
*/
update1e0f65e6e9e7faa6f6717a983c587e07Form.patch = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update1e0f65e6e9e7faa6f6717a983c587e07.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PATCH',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

update1e0f65e6e9e7faa6f6717a983c587e07.form = update1e0f65e6e9e7faa6f6717a983c587e07Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/deals/{deal}'
*/
const update3fadfbf82439acabbe6cf1bd28448fe6 = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update3fadfbf82439acabbe6cf1bd28448fe6.url(args, options),
    method: 'put',
})

update3fadfbf82439acabbe6cf1bd28448fe6.definition = {
    methods: ["put","patch"],
    url: '/api/v1/deals/{deal}',
} satisfies RouteDefinition<["put","patch"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/deals/{deal}'
*/
update3fadfbf82439acabbe6cf1bd28448fe6.url = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { deal: args }
    }

    if (Array.isArray(args)) {
        args = {
            deal: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        deal: args.deal,
    }

    return update3fadfbf82439acabbe6cf1bd28448fe6.definition.url
            .replace('{deal}', parsedArgs.deal.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/deals/{deal}'
*/
update3fadfbf82439acabbe6cf1bd28448fe6.put = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update3fadfbf82439acabbe6cf1bd28448fe6.url(args, options),
    method: 'put',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/deals/{deal}'
*/
update3fadfbf82439acabbe6cf1bd28448fe6.patch = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: update3fadfbf82439acabbe6cf1bd28448fe6.url(args, options),
    method: 'patch',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/deals/{deal}'
*/
const update3fadfbf82439acabbe6cf1bd28448fe6Form = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update3fadfbf82439acabbe6cf1bd28448fe6.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/deals/{deal}'
*/
update3fadfbf82439acabbe6cf1bd28448fe6Form.put = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update3fadfbf82439acabbe6cf1bd28448fe6.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/deals/{deal}'
*/
update3fadfbf82439acabbe6cf1bd28448fe6Form.patch = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update3fadfbf82439acabbe6cf1bd28448fe6.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PATCH',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

update3fadfbf82439acabbe6cf1bd28448fe6.form = update3fadfbf82439acabbe6cf1bd28448fe6Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/cases/{case}'
*/
const updatecf4393b1ce17a3a345cbac2875221a1f = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: updatecf4393b1ce17a3a345cbac2875221a1f.url(args, options),
    method: 'put',
})

updatecf4393b1ce17a3a345cbac2875221a1f.definition = {
    methods: ["put","patch"],
    url: '/api/v1/cases/{case}',
} satisfies RouteDefinition<["put","patch"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/cases/{case}'
*/
updatecf4393b1ce17a3a345cbac2875221a1f.url = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { case: args }
    }

    if (Array.isArray(args)) {
        args = {
            case: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        case: args.case,
    }

    return updatecf4393b1ce17a3a345cbac2875221a1f.definition.url
            .replace('{case}', parsedArgs.case.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/cases/{case}'
*/
updatecf4393b1ce17a3a345cbac2875221a1f.put = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: updatecf4393b1ce17a3a345cbac2875221a1f.url(args, options),
    method: 'put',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/cases/{case}'
*/
updatecf4393b1ce17a3a345cbac2875221a1f.patch = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: updatecf4393b1ce17a3a345cbac2875221a1f.url(args, options),
    method: 'patch',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/cases/{case}'
*/
const updatecf4393b1ce17a3a345cbac2875221a1fForm = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: updatecf4393b1ce17a3a345cbac2875221a1f.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/cases/{case}'
*/
updatecf4393b1ce17a3a345cbac2875221a1fForm.put = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: updatecf4393b1ce17a3a345cbac2875221a1f.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/cases/{case}'
*/
updatecf4393b1ce17a3a345cbac2875221a1fForm.patch = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: updatecf4393b1ce17a3a345cbac2875221a1f.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PATCH',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

updatecf4393b1ce17a3a345cbac2875221a1f.form = updatecf4393b1ce17a3a345cbac2875221a1fForm
/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
const update1fde92017f9cc32acc5d5d7026d0c655 = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update1fde92017f9cc32acc5d5d7026d0c655.url(args, options),
    method: 'put',
})

update1fde92017f9cc32acc5d5d7026d0c655.definition = {
    methods: ["put","patch"],
    url: '/api/v1/contracts/{contract}',
} satisfies RouteDefinition<["put","patch"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
update1fde92017f9cc32acc5d5d7026d0c655.url = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { contract: args }
    }

    if (Array.isArray(args)) {
        args = {
            contract: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        contract: args.contract,
    }

    return update1fde92017f9cc32acc5d5d7026d0c655.definition.url
            .replace('{contract}', parsedArgs.contract.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
update1fde92017f9cc32acc5d5d7026d0c655.put = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update1fde92017f9cc32acc5d5d7026d0c655.url(args, options),
    method: 'put',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
update1fde92017f9cc32acc5d5d7026d0c655.patch = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: update1fde92017f9cc32acc5d5d7026d0c655.url(args, options),
    method: 'patch',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
const update1fde92017f9cc32acc5d5d7026d0c655Form = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update1fde92017f9cc32acc5d5d7026d0c655.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
update1fde92017f9cc32acc5d5d7026d0c655Form.put = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update1fde92017f9cc32acc5d5d7026d0c655.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
update1fde92017f9cc32acc5d5d7026d0c655Form.patch = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update1fde92017f9cc32acc5d5d7026d0c655.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PATCH',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

update1fde92017f9cc32acc5d5d7026d0c655.form = update1fde92017f9cc32acc5d5d7026d0c655Form

/**
* Multiple routes resolve to \App\Http\Controllers\Api\V1\RecordController::update, so this export is a
* dictionary keyed by URI rather than a callable. Call a specific route with `update['<uri>'](...)`,
* or import the route by name from your generated `routes/` directory.
*/
export const update = {
    '/api/v1/leads/{lead}': update3184ecb3f5389c8bd3f51076dce68d82,
    '/api/v1/contacts/{contact}': update27e403e2f335e8ff023e904ffe866207,
    '/api/v1/accounts/{account}': update1e0f65e6e9e7faa6f6717a983c587e07,
    '/api/v1/deals/{deal}': update3fadfbf82439acabbe6cf1bd28448fe6,
    '/api/v1/cases/{case}': updatecf4393b1ce17a3a345cbac2875221a1f,
    '/api/v1/contracts/{contract}': update1fde92017f9cc32acc5d5d7026d0c655,
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/leads/{lead}'
*/
const destroy3184ecb3f5389c8bd3f51076dce68d82 = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy3184ecb3f5389c8bd3f51076dce68d82.url(args, options),
    method: 'delete',
})

destroy3184ecb3f5389c8bd3f51076dce68d82.definition = {
    methods: ["delete"],
    url: '/api/v1/leads/{lead}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/leads/{lead}'
*/
destroy3184ecb3f5389c8bd3f51076dce68d82.url = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { lead: args }
    }

    if (Array.isArray(args)) {
        args = {
            lead: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        lead: args.lead,
    }

    return destroy3184ecb3f5389c8bd3f51076dce68d82.definition.url
            .replace('{lead}', parsedArgs.lead.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/leads/{lead}'
*/
destroy3184ecb3f5389c8bd3f51076dce68d82.delete = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy3184ecb3f5389c8bd3f51076dce68d82.url(args, options),
    method: 'delete',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/leads/{lead}'
*/
const destroy3184ecb3f5389c8bd3f51076dce68d82Form = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy3184ecb3f5389c8bd3f51076dce68d82.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/leads/{lead}'
*/
destroy3184ecb3f5389c8bd3f51076dce68d82Form.delete = (args: { lead: string | number } | [lead: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy3184ecb3f5389c8bd3f51076dce68d82.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

destroy3184ecb3f5389c8bd3f51076dce68d82.form = destroy3184ecb3f5389c8bd3f51076dce68d82Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contacts/{contact}'
*/
const destroy27e403e2f335e8ff023e904ffe866207 = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy27e403e2f335e8ff023e904ffe866207.url(args, options),
    method: 'delete',
})

destroy27e403e2f335e8ff023e904ffe866207.definition = {
    methods: ["delete"],
    url: '/api/v1/contacts/{contact}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contacts/{contact}'
*/
destroy27e403e2f335e8ff023e904ffe866207.url = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { contact: args }
    }

    if (Array.isArray(args)) {
        args = {
            contact: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        contact: args.contact,
    }

    return destroy27e403e2f335e8ff023e904ffe866207.definition.url
            .replace('{contact}', parsedArgs.contact.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contacts/{contact}'
*/
destroy27e403e2f335e8ff023e904ffe866207.delete = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy27e403e2f335e8ff023e904ffe866207.url(args, options),
    method: 'delete',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contacts/{contact}'
*/
const destroy27e403e2f335e8ff023e904ffe866207Form = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy27e403e2f335e8ff023e904ffe866207.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contacts/{contact}'
*/
destroy27e403e2f335e8ff023e904ffe866207Form.delete = (args: { contact: string | number } | [contact: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy27e403e2f335e8ff023e904ffe866207.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

destroy27e403e2f335e8ff023e904ffe866207.form = destroy27e403e2f335e8ff023e904ffe866207Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/accounts/{account}'
*/
const destroy1e0f65e6e9e7faa6f6717a983c587e07 = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy1e0f65e6e9e7faa6f6717a983c587e07.url(args, options),
    method: 'delete',
})

destroy1e0f65e6e9e7faa6f6717a983c587e07.definition = {
    methods: ["delete"],
    url: '/api/v1/accounts/{account}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/accounts/{account}'
*/
destroy1e0f65e6e9e7faa6f6717a983c587e07.url = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { account: args }
    }

    if (Array.isArray(args)) {
        args = {
            account: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        account: args.account,
    }

    return destroy1e0f65e6e9e7faa6f6717a983c587e07.definition.url
            .replace('{account}', parsedArgs.account.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/accounts/{account}'
*/
destroy1e0f65e6e9e7faa6f6717a983c587e07.delete = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy1e0f65e6e9e7faa6f6717a983c587e07.url(args, options),
    method: 'delete',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/accounts/{account}'
*/
const destroy1e0f65e6e9e7faa6f6717a983c587e07Form = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy1e0f65e6e9e7faa6f6717a983c587e07.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/accounts/{account}'
*/
destroy1e0f65e6e9e7faa6f6717a983c587e07Form.delete = (args: { account: string | number } | [account: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy1e0f65e6e9e7faa6f6717a983c587e07.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

destroy1e0f65e6e9e7faa6f6717a983c587e07.form = destroy1e0f65e6e9e7faa6f6717a983c587e07Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/deals/{deal}'
*/
const destroy3fadfbf82439acabbe6cf1bd28448fe6 = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy3fadfbf82439acabbe6cf1bd28448fe6.url(args, options),
    method: 'delete',
})

destroy3fadfbf82439acabbe6cf1bd28448fe6.definition = {
    methods: ["delete"],
    url: '/api/v1/deals/{deal}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/deals/{deal}'
*/
destroy3fadfbf82439acabbe6cf1bd28448fe6.url = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { deal: args }
    }

    if (Array.isArray(args)) {
        args = {
            deal: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        deal: args.deal,
    }

    return destroy3fadfbf82439acabbe6cf1bd28448fe6.definition.url
            .replace('{deal}', parsedArgs.deal.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/deals/{deal}'
*/
destroy3fadfbf82439acabbe6cf1bd28448fe6.delete = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy3fadfbf82439acabbe6cf1bd28448fe6.url(args, options),
    method: 'delete',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/deals/{deal}'
*/
const destroy3fadfbf82439acabbe6cf1bd28448fe6Form = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy3fadfbf82439acabbe6cf1bd28448fe6.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/deals/{deal}'
*/
destroy3fadfbf82439acabbe6cf1bd28448fe6Form.delete = (args: { deal: string | number } | [deal: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy3fadfbf82439acabbe6cf1bd28448fe6.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

destroy3fadfbf82439acabbe6cf1bd28448fe6.form = destroy3fadfbf82439acabbe6cf1bd28448fe6Form
/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/cases/{case}'
*/
const destroycf4393b1ce17a3a345cbac2875221a1f = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroycf4393b1ce17a3a345cbac2875221a1f.url(args, options),
    method: 'delete',
})

destroycf4393b1ce17a3a345cbac2875221a1f.definition = {
    methods: ["delete"],
    url: '/api/v1/cases/{case}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/cases/{case}'
*/
destroycf4393b1ce17a3a345cbac2875221a1f.url = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { case: args }
    }

    if (Array.isArray(args)) {
        args = {
            case: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        case: args.case,
    }

    return destroycf4393b1ce17a3a345cbac2875221a1f.definition.url
            .replace('{case}', parsedArgs.case.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/cases/{case}'
*/
destroycf4393b1ce17a3a345cbac2875221a1f.delete = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroycf4393b1ce17a3a345cbac2875221a1f.url(args, options),
    method: 'delete',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/cases/{case}'
*/
const destroycf4393b1ce17a3a345cbac2875221a1fForm = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroycf4393b1ce17a3a345cbac2875221a1f.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/cases/{case}'
*/
destroycf4393b1ce17a3a345cbac2875221a1fForm.delete = (args: { case: string | number } | [caseParam: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroycf4393b1ce17a3a345cbac2875221a1f.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

destroycf4393b1ce17a3a345cbac2875221a1f.form = destroycf4393b1ce17a3a345cbac2875221a1fForm
/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contracts/{contract}'
*/
const destroy1fde92017f9cc32acc5d5d7026d0c655 = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy1fde92017f9cc32acc5d5d7026d0c655.url(args, options),
    method: 'delete',
})

destroy1fde92017f9cc32acc5d5d7026d0c655.definition = {
    methods: ["delete"],
    url: '/api/v1/contracts/{contract}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contracts/{contract}'
*/
destroy1fde92017f9cc32acc5d5d7026d0c655.url = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { contract: args }
    }

    if (Array.isArray(args)) {
        args = {
            contract: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        contract: args.contract,
    }

    return destroy1fde92017f9cc32acc5d5d7026d0c655.definition.url
            .replace('{contract}', parsedArgs.contract.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contracts/{contract}'
*/
destroy1fde92017f9cc32acc5d5d7026d0c655.delete = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy1fde92017f9cc32acc5d5d7026d0c655.url(args, options),
    method: 'delete',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contracts/{contract}'
*/
const destroy1fde92017f9cc32acc5d5d7026d0c655Form = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy1fde92017f9cc32acc5d5d7026d0c655.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contracts/{contract}'
*/
destroy1fde92017f9cc32acc5d5d7026d0c655Form.delete = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy1fde92017f9cc32acc5d5d7026d0c655.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

destroy1fde92017f9cc32acc5d5d7026d0c655.form = destroy1fde92017f9cc32acc5d5d7026d0c655Form

/**
* Multiple routes resolve to \App\Http\Controllers\Api\V1\RecordController::destroy, so this export is a
* dictionary keyed by URI rather than a callable. Call a specific route with `destroy['<uri>'](...)`,
* or import the route by name from your generated `routes/` directory.
*/
export const destroy = {
    '/api/v1/leads/{lead}': destroy3184ecb3f5389c8bd3f51076dce68d82,
    '/api/v1/contacts/{contact}': destroy27e403e2f335e8ff023e904ffe866207,
    '/api/v1/accounts/{account}': destroy1e0f65e6e9e7faa6f6717a983c587e07,
    '/api/v1/deals/{deal}': destroy3fadfbf82439acabbe6cf1bd28448fe6,
    '/api/v1/cases/{case}': destroycf4393b1ce17a3a345cbac2875221a1f,
    '/api/v1/contracts/{contract}': destroy1fde92017f9cc32acc5d5d7026d0c655,
}

const RecordController = { index, show, store, update, destroy }

export default RecordController