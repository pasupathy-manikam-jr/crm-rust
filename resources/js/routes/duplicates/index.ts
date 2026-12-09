import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../wayfinder'
/**
* @see \App\Http\Controllers\DuplicateController::index
* @see app/Http/Controllers/DuplicateController.php:17
* @route '/duplicates/{type}'
*/
export const index = (args: { type: string | number } | [type: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(args, options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/duplicates/{type}',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\DuplicateController::index
* @see app/Http/Controllers/DuplicateController.php:17
* @route '/duplicates/{type}'
*/
index.url = (args: { type: string | number } | [type: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { type: args }
    }

    if (Array.isArray(args)) {
        args = {
            type: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        type: args.type,
    }

    return index.definition.url
            .replace('{type}', parsedArgs.type.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\DuplicateController::index
* @see app/Http/Controllers/DuplicateController.php:17
* @route '/duplicates/{type}'
*/
index.get = (args: { type: string | number } | [type: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\DuplicateController::index
* @see app/Http/Controllers/DuplicateController.php:17
* @route '/duplicates/{type}'
*/
index.head = (args: { type: string | number } | [type: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(args, options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\DuplicateController::index
* @see app/Http/Controllers/DuplicateController.php:17
* @route '/duplicates/{type}'
*/
const indexForm = (args: { type: string | number } | [type: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\DuplicateController::index
* @see app/Http/Controllers/DuplicateController.php:17
* @route '/duplicates/{type}'
*/
indexForm.get = (args: { type: string | number } | [type: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\DuplicateController::index
* @see app/Http/Controllers/DuplicateController.php:17
* @route '/duplicates/{type}'
*/
indexForm.head = (args: { type: string | number } | [type: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

index.form = indexForm

/**
* @see \App\Http\Controllers\DuplicateController::merge
* @see app/Http/Controllers/DuplicateController.php:36
* @route '/duplicates/{type}/merge'
*/
export const merge = (args: { type: string | number } | [type: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: merge.url(args, options),
    method: 'post',
})

merge.definition = {
    methods: ["post"],
    url: '/duplicates/{type}/merge',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\DuplicateController::merge
* @see app/Http/Controllers/DuplicateController.php:36
* @route '/duplicates/{type}/merge'
*/
merge.url = (args: { type: string | number } | [type: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { type: args }
    }

    if (Array.isArray(args)) {
        args = {
            type: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        type: args.type,
    }

    return merge.definition.url
            .replace('{type}', parsedArgs.type.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\DuplicateController::merge
* @see app/Http/Controllers/DuplicateController.php:36
* @route '/duplicates/{type}/merge'
*/
merge.post = (args: { type: string | number } | [type: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: merge.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\DuplicateController::merge
* @see app/Http/Controllers/DuplicateController.php:36
* @route '/duplicates/{type}/merge'
*/
const mergeForm = (args: { type: string | number } | [type: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: merge.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\DuplicateController::merge
* @see app/Http/Controllers/DuplicateController.php:36
* @route '/duplicates/{type}/merge'
*/
mergeForm.post = (args: { type: string | number } | [type: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: merge.url(args, options),
    method: 'post',
})

merge.form = mergeForm

const duplicates = {
    index: Object.assign(index, index),
    merge: Object.assign(merge, merge),
}

export default duplicates