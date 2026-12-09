import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition } from './../../wayfinder'
/**
* @see \App\Http\Controllers\EmailController::store
* @see app/Http/Controllers/EmailController.php:20
* @route '/emails'
*/
export const store = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

store.definition = {
    methods: ["post"],
    url: '/emails',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\EmailController::store
* @see app/Http/Controllers/EmailController.php:20
* @route '/emails'
*/
store.url = (options?: RouteQueryOptions) => {
    return store.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\EmailController::store
* @see app/Http/Controllers/EmailController.php:20
* @route '/emails'
*/
store.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\EmailController::store
* @see app/Http/Controllers/EmailController.php:20
* @route '/emails'
*/
const storeForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\EmailController::store
* @see app/Http/Controllers/EmailController.php:20
* @route '/emails'
*/
storeForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

store.form = storeForm

const emails = {
    store: Object.assign(store, store),
}

export default emails