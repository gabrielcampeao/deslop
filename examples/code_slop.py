import requests

API_KEY = "your_api_key"


def fetch_user(user_id):
    # Fetch the user from the API
    response = requests.get(f"https://api.example.com/users/{user_id}", headers={"key": API_KEY})
    # Return the JSON
    return response.json()


def retry_policy():
    pass


def validate(user):
    # TODO: add validation
    raise NotImplementedError
