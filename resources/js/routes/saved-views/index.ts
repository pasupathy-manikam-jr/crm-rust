import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../wayfinder'
/**
* @see \App\Http\Controllers\SavedViewController::store
* @see app/Http/Controllers/SavedViewController.php:16
* @route '/saved-views'
*/
export const store = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

store.definition = {
    methods: ["post"],
    url: '/saved-views',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\SavedViewController::store
* @see app/Http/Controllers/SavedViewController.php:16
* @route '/saved-views'
*/
store.url = (options?: RouteQueryOptions) => {
    return store.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\SavedViewController::store
* @see app/Http/Controllers/SavedViewController.php:16
* @route '/saved-views'
*/
store.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\SavedViewController::store
* @see app/Http/Controllers/SavedViewController.php:16
* @route '/saved-views'
*/
const storeForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\SavedViewController::store
* @see app/Http/Controllers/SavedViewController.php:16
* @route '/saved-views'
*/
storeForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

store.form = storeForm

/**
* @see \App\Http\Controllers\SavedViewController::destroy
* @see app/Http/Controllers/SavedViewController.php:40
* @route '/saved-views/{view}'
*/
export const destroy = (args: { view: string | number } | [view: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

destroy.definition = {
    methods: ["delete"],
    url: '/saved-views/{view}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\SavedViewController::destroy
* @see app/Http/Controllers/SavedViewController.php:40
* @route '/saved-views/{view}'
*/
destroy.url = (args: { view: string | number } | [view: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { view: args }
    }

    if (Array.isArray(args)) {
        args = {
            view: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        view: args.view,
    }

    return destroy.definition.url
            .replace('{view}', parsedArgs.view.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\SavedViewController::destroy
* @see app/Http/Controllers/SavedViewController.php:40
* @route '/saved-views/{view}'
*/
destroy.delete = (args: { view: string | number } | [view: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

/**
* @see \App\Http\Controllers\SavedViewController::destroy
* @see app/Http/Controllers/SavedViewController.php:40
* @route '/saved-views/{view}'
*/
const destroyForm = (args: { view: string | number } | [view: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\SavedViewController::destroy
* @see app/Http/Controllers/SavedViewController.php:40
* @route '/saved-views/{view}'
*/
destroyForm.delete = (args: { view: string | number } | [view: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

destroy.form = destroyForm

const savedViews = {
    store: Object.assign(store, store),
    destroy: Object.assign(destroy, destroy),
}

export default savedViews